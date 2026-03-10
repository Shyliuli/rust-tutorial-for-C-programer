#![allow(non_camel_case_types)]

use std::ffi::CStr;
use std::mem::size_of;
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

// `#![allow(...)]` 是作用于整个文件的属性。
// 这里保留 `size_t` 这样的 C 风格名字，所以关闭对应的命名警告。
//
// 这份代码依然故意写得接近 C，方便和根目录下的 `student.c` 对照阅读。
// 但从第 4 章开始，我们会做第一次“小步快跑”式改造：
// 数据结构和内存管理先保留，输出则从 `printf` 切到 `println!`。
// 到了第 5 章，我们也会顺手把一部分变量写法改得更 Rust 一些：
// 例如用解构把字段一次取出、用遮蔽承接类型转换。
// 第 6 章则会顺手认识这里反复出现的基本类型，并做一点小改造：
// 比如内部业务字段改用 `i32`，长度和下标继续使用 `usize`，
// 而“成功/失败”这种状态则改用 `bool`。
type size_t = usize; // `usize` 是和指针同宽的无符号整数，可对应 C 的 `size_t`。

#[repr(C)] // `#[repr(C)]` 表示按 C 的内存布局排布结构体，做 FFI 时几乎是必需的。
struct Student {
    id: i32,
    name: *mut c_char, // `*mut T` 是可变裸指针，最接近 C 里的 `T *`。
    score: i32,
}

#[repr(C)]
struct StudentTable {
    arr: *mut Student,
    len: size_t,
    cap: size_t,
}

// `extern "C"` 表示这些函数按 C 的调用约定工作。
// 这里已经不再调用 `printf`，但仍然保留 C 风格的内存管理和 `qsort`。
unsafe extern "C" {
    fn malloc(size: size_t) -> *mut c_void;
    fn realloc(ptr: *mut c_void, size: size_t) -> *mut c_void;
    fn free(ptr: *mut c_void);
    fn strlen(s: *const c_char) -> size_t;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: size_t) -> *mut c_void;
    fn qsort(
        base: *mut c_void,
        nmemb: size_t,
        size: size_t,
        compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

// `unsafe fn` 表示“调用这个函数的人必须额外小心”。
// 在 Rust 2024 里，函数体内真正危险的操作仍然要写进 `unsafe { ... }` 里。
unsafe fn cstr_dup(src: *const c_char) -> *mut c_char {
    let len: size_t;
    let dst: *mut c_char;

    unsafe {
        len = strlen(src);
        dst = malloc(len + 1) as *mut c_char; // `as` 是类型转换，相当于 C 的 `(type)`.
    }

    if dst.is_null() {
        return ptr::null_mut(); // `ptr::null_mut()` 就是空可变指针，可理解为 `NULL`.
    }

    unsafe {
        memcpy(dst as *mut c_void, src as *const c_void, len + 1);
    }

    dst
}

unsafe fn cstr_to_string(ptr: *const c_char) -> String {
    // `CStr::from_ptr` 会把 C 风格的字符串转换成 Rust 的字符串。
    // 你先不需要管这是怎么实现的
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

unsafe fn table_free_all(t: *mut StudentTable) {
    let mut i: size_t = 0;
    let len: size_t;
    let arr: *mut Student;

    unsafe {
        len = (*t).len; // `(*t).len` 等价于 C 里的 `t->len`.
        arr = (*t).arr;
    }

    while i < len {
        unsafe {
            // `.add(i)` 表示指针向后移动 `i` 个元素，所以这里等价于 `arr[i].name`.
            free((*arr.add(i)).name as *mut c_void);
        }
        i += 1;
    }

    unsafe {
        free(arr as *mut c_void);
        (*t).arr = ptr::null_mut();
        (*t).len = 0;
        (*t).cap = 0;
    }
}

unsafe fn table_reserve_one_more(t: *mut StudentTable) -> bool {
    let len: size_t;
    let cap: size_t;

    unsafe {
        len = (*t).len;
        cap = (*t).cap;
    }

    if len < cap {
        return true;
    }

    let new_cap: size_t;
    if cap == 0 {
        new_cap = 4;
    } else {
        new_cap = cap * 2;
    }

    let new_arr: *mut Student;
    unsafe {
        // `size_of::<Student>()` 相当于 C 的 `sizeof(Student)`。
        // 这里的 `::<Student>` 是“把类型参数写明白”。
        new_arr = realloc((*t).arr as *mut c_void, new_cap * size_of::<Student>()) as *mut Student;
    }

    if new_arr.is_null() {
        println!("realloc failed");
        return false;
    }

    unsafe {
        (*t).arr = new_arr;
        (*t).cap = new_cap;
    }

    true
}

// 这里返回 `isize`，是因为当前仍沿用 C 风格的约定：找不到时返回 `-1`。
unsafe fn table_find_index_by_id(t: *mut StudentTable, id: i32) -> isize {
    let mut i: size_t = 0;
    let len: size_t;
    let arr: *mut Student;

    unsafe {
        len = (*t).len;
        arr = (*t).arr;
    }

    while i < len {
        unsafe {
            if (*arr.add(i)).id == id {
                return i as isize;
            }
        }
        i += 1;
    }

    -1
}

unsafe fn table_add_student(
    t: *mut StudentTable,
    id: i32,
    name: *const c_char,
    score: i32,
) -> bool {
    unsafe {
        if table_find_index_by_id(t, id) >= 0 {
            println!("add failed: id already exists: {}", id);
            return false;
        }
    }

    let name_copy: *mut c_char;
    unsafe {
        name_copy = cstr_dup(name);
    }

    if name_copy.is_null() {
        println!("malloc failed");
        return false;
    }

    unsafe {
        if !table_reserve_one_more(t) {
            free(name_copy as *mut c_void);
            return false;
        }
    }

    unsafe {
        let dst = (*t).arr.add((*t).len); // 等价于 C 的 `&t->arr[t->len]`.
        (*dst).id = id;
        (*dst).name = name_copy;
        (*dst).score = score;
        (*t).len += 1;
    }

    true
}

unsafe fn table_update_student(
    t: *mut StudentTable,
    id: i32,
    new_name: *const c_char,
    new_score: i32,
) -> bool {
    let idx: isize;
    unsafe {
        idx = table_find_index_by_id(t, id);
    }

    if idx < 0 {
        println!("update failed: id not found: {}", id);
        return false;
    }

    let idx = idx as usize;

    let name_copy: *mut c_char;
    unsafe {
        name_copy = cstr_dup(new_name);
    }

    if name_copy.is_null() {
        println!("malloc failed");
        return false;
    }

    unsafe {
        let p = (*t).arr.add(idx);
        free((*p).name as *mut c_void);
        (*p).name = name_copy;
        (*p).score = new_score;
    }

    true
}

unsafe fn table_delete_student(t: *mut StudentTable, id: i32) -> bool {
    let idx: isize;
    unsafe {
        idx = table_find_index_by_id(t, id);
    }

    if idx < 0 {
        println!("delete failed: id not found: {}", id);
        return false;
    }

    // 同名遮蔽：检查通过后，把 `isize` 下标转换成真正用于索引的 `usize`。
    let idx = idx as usize;

    unsafe {
        free((*(*t).arr.add(idx)).name as *mut c_void);
    }

    let mut i = idx;
    unsafe {
        while i + 1 < (*t).len {
            let current = (*t).arr.add(i);
            let next = (*t).arr.add(i + 1);

            // 这里手动拷贝字段，避免使用 `Copy/Clone` 这类本章还没讲的 Rust 特性。
            (*current).id = (*next).id;
            (*current).name = (*next).name;
            (*current).score = (*next).score;
            i += 1;
        }

        (*t).len -= 1;
    }

    true
}

unsafe fn print_student(p: *const Student) {
    // 用元组解构一次把字段取出来；这里先拿到的 `name` 仍然是 C 风格的 `char *`。
    let (id, name, score) = unsafe { ((*p).id, (*p).name, (*p).score) };
    // 同名遮蔽：把 `name` 从裸指针转换成 Rust 字符串，后面的打印逻辑就更直观了。
    let name = unsafe { cstr_to_string(name) };
    println!("id={:<4} name={:<12} score={}", id, name, score);
}

unsafe fn table_list_all(t: *mut StudentTable) {
    let len: size_t;
    let arr: *mut Student;

    unsafe {
        len = (*t).len;
        arr = (*t).arr;
    }

    println!("students: {}", len);

    let mut i: size_t = 0;
    while i < len {
        unsafe {
            print_student(arr.add(i));
        }
        i += 1;
    }
}

unsafe fn table_find_and_print(t: *mut StudentTable, id: i32) {
    let idx: isize;
    unsafe {
        idx = table_find_index_by_id(t, id);
    }

    if idx < 0 {
        println!("id not found: {}", id);
        return;
    }

    let idx = idx as usize;

    unsafe {
        print_student((*t).arr.add(idx));
    }
}

unsafe extern "C" fn student_cmp_score(a: *const c_void, b: *const c_void) -> c_int {
    unsafe {
        let (id_a, score_a) = ((*(a as *const Student)).id, (*(a as *const Student)).score);
        let (id_b, score_b) = ((*(b as *const Student)).id, (*(b as *const Student)).score);

        if score_a > score_b {
            return -1;
        }
        if score_a < score_b {
            return 1;
        }
        if id_a < id_b {
            return -1;
        }
        if id_a > id_b {
            return 1;
        }
    }

    0
}

unsafe fn table_sort_by_score(t: *mut StudentTable) {
    unsafe {
        if (*t).len > 1 {
            qsort(
                (*t).arr as *mut c_void,
                (*t).len,
                size_of::<Student>(),
                student_cmp_score,
            );
        }
    }
}

unsafe fn table_print_stats(t: *mut StudentTable) {
    unsafe {
        if (*t).len == 0 {
            println!("stats: no students");
            return;
        }
    }

    let mut i: size_t = 0;
    let mut sum: i32 = 0;
    let mut best: i32;
    let mut worst: i32;
    let mut pass_count: i32 = 0;

    unsafe {
        best = (*(*t).arr.add(0)).score;
        worst = (*(*t).arr.add(0)).score;

        while i < (*t).len {
            let score = (*(*t).arr.add(i)).score;
            sum += score;
            if score > best {
                best = score;
            }
            if score < worst {
                worst = score;
            }
            if score >= 60 {
                pass_count += 1;
            }
            i += 1;
        }

        println!("count      = {}", (*t).len);
        // 平均值需要浮点除法，所以把整数显式转换成 `f64`。
        println!("average    = {:.2}", sum as f64 / (*t).len as f64);
        println!("best       = {}", best);
        println!("worst      = {}", worst);
        println!("pass_count = {}", pass_count);
    }
}

unsafe fn seed_sample(t: *mut StudentTable) -> bool {
    unsafe {
        if !table_add_student(t, 1001, c"Ada".as_ptr(), 92) {
            return false;
        }
        if !table_add_student(t, 1002, c"Bob".as_ptr(), 75) {
            return false;
        }
        if !table_add_student(t, 1003, c"Cindy".as_ptr(), 58) {
            return false;
        }
        if !table_add_student(t, 1004, c"David".as_ptr(), 81) {
            return false;
        }
    }

    true
}

unsafe fn run_demo(t: *mut StudentTable) -> bool {
    println!("-- initial --");
    unsafe {
        table_list_all(t);
    }

    println!();
    println!("-- find 1002 --");
    unsafe {
        table_find_and_print(t, 1002);
    }

    println!();
    println!("-- add 1005 Eric 88 --");
    unsafe {
        if !table_add_student(t, 1005, c"Eric".as_ptr(), 88) {
            return false;
        }
        table_list_all(t);
    }

    println!();
    println!("-- update 1002 Bobby 95 --");
    unsafe {
        if !table_update_student(t, 1002, c"Bobby".as_ptr(), 95) {
            return false;
        }
        table_list_all(t);
    }

    println!();
    println!("-- delete 1003 --");
    unsafe {
        if !table_delete_student(t, 1003) {
            return false;
        }
        table_list_all(t);
    }

    println!();
    println!("-- sort by score --");
    unsafe {
        table_sort_by_score(t);
        table_list_all(t);
    }

    println!();
    println!("-- stats --");
    unsafe {
        table_print_stats(t);
    }

    true
}

fn main() {
    // Rust 初始化结构体时使用 `Type { field: value }` 语法，和 C99 的指定初始化很像。
    let mut table = StudentTable {
        arr: ptr::null_mut(),
        len: 0,
        cap: 0,
    };

    unsafe {
        // `&mut table` 是“可变引用”，可以先把它理解成“临时借来改一改”。
        // 当函数参数需要 `*mut StudentTable` 时，Rust 会自动把它转换成裸指针。
        if seed_sample(&mut table) {
            let _ = run_demo(&mut table);
        }
        table_free_all(&mut table);
    }
}
