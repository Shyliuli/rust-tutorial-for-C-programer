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
// 第 7 章则继续收紧接口：只读时借用 `&T`，需要修改时借用 `&mut T`，
// 让“谁只是看一眼，谁真的要改数据”直接写进函数签名。
// 第 8 章则会继续往前走一步：把“连续一段 Student”借成切片 `&[Student]`，
// 这样查找、遍历、统计时就不必一直手写裸指针。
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

fn cstr_dup(src: &CStr) -> *mut c_char {
    let len: size_t;
    let dst: *mut c_char;

    unsafe {
        len = strlen(src.as_ptr());
        dst = malloc(len + 1) as *mut c_char; // `as` 是类型转换，相当于 C 的 `(type)`.
    }

    if dst.is_null() {
        return ptr::null_mut(); // `ptr::null_mut()` 就是空可变指针，可理解为 `NULL`.
    }

    unsafe {
        memcpy(dst as *mut c_void, src.as_ptr() as *const c_void, len + 1);
    }

    dst
}

fn cstr_to_string(ptr: *const c_char) -> String {
    // `CStr::from_ptr` 会把 C 风格的字符串转换成 Rust 的字符串。
    // 你先不需要管这是怎么实现的
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn table_as_slice(t: &StudentTable) -> &[Student] {
    if t.len == 0 {
        return &[];
    }

    unsafe { std::slice::from_raw_parts(t.arr, t.len) }
}

fn table_free_all(t: &mut StudentTable) {
    let mut i: size_t = 0;
    let len = t.len;
    let arr = t.arr;

    while i < len {
        unsafe {
            // `.add(i)` 表示指针向后移动 `i` 个元素，所以这里等价于 `arr[i].name`.
            free((*arr.add(i)).name as *mut c_void);
        }
        i += 1;
    }

    unsafe {
        free(arr as *mut c_void);
    }
    t.arr = ptr::null_mut();
    t.len = 0;
    t.cap = 0;
}

fn table_reserve_one_more(t: &mut StudentTable) -> bool {
    let len = t.len;
    let cap = t.cap;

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
        new_arr = realloc(t.arr as *mut c_void, new_cap * size_of::<Student>()) as *mut Student;
    }

    if new_arr.is_null() {
        println!("realloc failed");
        return false;
    }

    t.arr = new_arr;
    t.cap = new_cap;
    true
}

// 这里返回 `isize`，是因为当前仍沿用 C 风格的约定：找不到时返回 `-1`。
fn table_find_index_by_id(t: &StudentTable, id: i32) -> isize {
    let students = table_as_slice(t);
    let mut i = 0;

    while i < students.len() {
        if students[i].id == id {
            return i as isize;
        }
        i += 1;
    }

    -1
}

fn table_add_student(t: &mut StudentTable, id: i32, name: &CStr, score: i32) -> bool {
    if table_find_index_by_id(t, id) >= 0 {
        println!("add failed: id already exists: {}", id);
        return false;
    }

    let name_copy = cstr_dup(name);
    if name_copy.is_null() {
        println!("malloc failed");
        return false;
    }

    if !table_reserve_one_more(t) {
        unsafe {
            free(name_copy as *mut c_void);
        }
        return false;
    }

    unsafe {
        let dst = t.arr.add(t.len); // 等价于 C 的 `&t->arr[t->len]`.
        (*dst).id = id;
        (*dst).name = name_copy;
        (*dst).score = score;
    }
    t.len += 1;

    true
}

fn table_update_student(t: &mut StudentTable, id: i32, new_name: &CStr, new_score: i32) -> bool {
    let idx = table_find_index_by_id(t, id);
    if idx < 0 {
        println!("update failed: id not found: {}", id);
        return false;
    }

    let idx = idx as usize;
    let name_copy = cstr_dup(new_name);
    if name_copy.is_null() {
        println!("malloc failed");
        return false;
    }

    unsafe {
        let p = t.arr.add(idx);
        free((*p).name as *mut c_void);
        (*p).name = name_copy;
        (*p).score = new_score;
    }

    true
}

fn table_delete_student(t: &mut StudentTable, id: i32) -> bool {
    let idx = table_find_index_by_id(t, id);
    if idx < 0 {
        println!("delete failed: id not found: {}", id);
        return false;
    }

    // 同名遮蔽：检查通过后，把 `isize` 下标转换成真正用于索引的 `usize`。
    let idx = idx as usize;

    unsafe {
        free((*(t.arr.add(idx))).name as *mut c_void);
    }

    let mut i = idx;
    unsafe {
        while i + 1 < t.len {
            let current = t.arr.add(i);
            let next = t.arr.add(i + 1);

            // 这里手动拷贝字段，避免使用 `Copy/Clone` 这类本章还没讲的 Rust 特性。
            (*current).id = (*next).id;
            (*current).name = (*next).name;
            (*current).score = (*next).score;
            i += 1;
        }
    }
    t.len -= 1;

    true
}

fn print_student(p: &Student) {
    // 用共享借用 `&Student` 就足够了，因为这里只是读取字段并打印。
    let (id, name, score) = (p.id, p.name, p.score);
    // 同名遮蔽：把 `name` 从裸指针转换成 Rust 字符串，后面的打印逻辑就更直观了。
    let name = cstr_to_string(name);
    println!("id={:<4} name={:<12} score={}", id, name, score);
}

fn table_list_all(t: &StudentTable) {
    let students = table_as_slice(t);
    println!("students: {}", students.len());

    let mut i = 0;
    while i < students.len() {
        print_student(&students[i]);
        i += 1;
    }
}

fn table_find_and_print(t: &StudentTable, id: i32) {
    let idx = table_find_index_by_id(t, id);
    if idx < 0 {
        println!("id not found: {}", id);
        return;
    }

    let idx = idx as usize;
    print_student(&table_as_slice(t)[idx]);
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

fn table_sort_by_score(t: &mut StudentTable) {
    unsafe {
        if t.len > 1 {
            qsort(
                t.arr as *mut c_void,
                t.len,
                size_of::<Student>(),
                student_cmp_score,
            );
        }
    }
}

fn table_print_stats(t: &StudentTable) {
    let students = table_as_slice(t);
    if students.is_empty() {
        println!("stats: no students");
        return;
    }

    let mut sum: i32 = 0;
    let mut best = students[0].score;
    let mut worst = students[0].score;
    let mut pass_count: i32 = 0;

    let mut i = 0;
    while i < students.len() {
        let score = students[i].score;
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

    println!("count      = {}", students.len());
    // 平均值需要浮点除法，所以把整数显式转换成 `f64`。
    println!("average    = {:.2}", sum as f64 / students.len() as f64);
    println!("best       = {}", best);
    println!("worst      = {}", worst);
    println!("pass_count = {}", pass_count);
}

fn seed_sample(t: &mut StudentTable) -> bool {
    if !table_add_student(t, 1001, c"Ada", 92) {
        return false;
    }
    if !table_add_student(t, 1002, c"Bob", 75) {
        return false;
    }
    if !table_add_student(t, 1003, c"Cindy", 58) {
        return false;
    }
    if !table_add_student(t, 1004, c"David", 81) {
        return false;
    }

    true
}

fn run_demo(t: &mut StudentTable) -> bool {
    println!("-- initial --");
    table_list_all(t);

    println!();
    println!("-- find 1002 --");
    table_find_and_print(t, 1002);

    println!();
    println!("-- add 1005 Eric 88 --");
    if !table_add_student(t, 1005, c"Eric", 88) {
        return false;
    }
    table_list_all(t);

    println!();
    println!("-- update 1002 Bobby 95 --");
    if !table_update_student(t, 1002, c"Bobby", 95) {
        return false;
    }
    table_list_all(t);

    println!();
    println!("-- delete 1003 --");
    if !table_delete_student(t, 1003) {
        return false;
    }
    table_list_all(t);

    println!();
    println!("-- sort by score --");
    table_sort_by_score(t);
    table_list_all(t);

    println!();
    println!("-- stats --");
    table_print_stats(t);

    true
}

fn main() {
    // Rust 初始化结构体时使用 `Type { field: value }` 语法，和 C99 的指定初始化很像。
    let mut table = StudentTable {
        arr: ptr::null_mut(),
        len: 0,
        cap: 0,
    };

    // 第 7 章开始，主要函数接口已经改成了引用：
    // `&mut table` 表示“我把表可变地借出去”，而不是把所有权交出去。
    if seed_sample(&mut table) {
        let _ = run_demo(&mut table);
    }
    table_free_all(&mut table);
}
