#![allow(non_camel_case_types)]

use std::mem::size_of;
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

// `#![allow(...)]` 是作用于整个文件的属性。
// 这里保留 `size_t` 这样的 C 风格名字，所以关闭对应的命名警告。
//
// 这份代码故意写得接近 C，方便和根目录下的 `student.c` 对照阅读。
// `fn` 定义函数，`let` 声明局部变量，`let mut` 表示这个局部变量之后还能修改。
// `::` 是命名空间分隔符，可以理解成“到这个模块里找这个名字”。
type size_t = usize; // `usize` 是和指针同宽的无符号整数，可对应 C 的 `size_t`。

#[repr(C)] // `#[repr(C)]` 表示按 C 的内存布局排布结构体，做 FFI 时几乎是必需的。
struct Student {
    id: c_int,
    name: *mut c_char, // `*mut T` 是可变裸指针，最接近 C 里的 `T *`。
    score: c_int,
}

#[repr(C)]
struct StudentTable {
    arr: *mut Student,
    len: size_t,
    cap: size_t,
}

// `extern "C"` 表示这些函数按 C 的调用约定工作。
// `unsafe extern "C"` 表示“声明没问题，但调用时需要你自己保证安全”。
unsafe extern "C" {
    fn printf(fmt: *const c_char, ...) -> c_int; // `*const T` 类似 C 里的 `const T *`。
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

    return dst;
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

unsafe fn table_reserve_one_more(t: *mut StudentTable) -> c_int {
    let len: size_t;
    let cap: size_t;

    unsafe {
        len = (*t).len;
        cap = (*t).cap;
    }

    if len < cap {
        return 1;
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
        unsafe {
            printf(c"realloc failed\n".as_ptr());
        }
        return 0;
    }

    unsafe {
        (*t).arr = new_arr;
        (*t).cap = new_cap;
    }

    return 1;
}

unsafe fn table_find_index_by_id(t: *mut StudentTable, id: c_int) -> isize {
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

    return -1;
}

unsafe fn table_add_student(
    t: *mut StudentTable,
    id: c_int,
    name: *const c_char,
    score: c_int,
) -> c_int {
    unsafe {
        if table_find_index_by_id(t, id) >= 0 {
            printf(c"add failed: id already exists: %d\n".as_ptr(), id);
            return 0;
        }
    }

    let name_copy: *mut c_char;
    unsafe {
        name_copy = cstr_dup(name);
    }

    if name_copy.is_null() {
        unsafe {
            printf(c"malloc failed\n".as_ptr());
        }
        return 0;
    }

    unsafe {
        if table_reserve_one_more(t) == 0 {
            free(name_copy as *mut c_void);
            return 0;
        }
    }

    unsafe {
        let dst = (*t).arr.add((*t).len); // 等价于 C 的 `&t->arr[t->len]`.
        (*dst).id = id;
        (*dst).name = name_copy;
        (*dst).score = score;
        (*t).len += 1;
    }

    return 1;
}

unsafe fn table_update_student(
    t: *mut StudentTable,
    id: c_int,
    new_name: *const c_char,
    new_score: c_int,
) -> c_int {
    let idx: isize;
    unsafe {
        idx = table_find_index_by_id(t, id);
    }

    if idx < 0 {
        unsafe {
            printf(c"update failed: id not found: %d\n".as_ptr(), id);
        }
        return 0;
    }

    let name_copy: *mut c_char;
    unsafe {
        name_copy = cstr_dup(new_name);
    }

    if name_copy.is_null() {
        unsafe {
            printf(c"malloc failed\n".as_ptr());
        }
        return 0;
    }

    unsafe {
        let p = (*t).arr.add(idx as usize);
        free((*p).name as *mut c_void);
        (*p).name = name_copy;
        (*p).score = new_score;
    }

    return 1;
}

unsafe fn table_delete_student(t: *mut StudentTable, id: c_int) -> c_int {
    let idx: isize;
    unsafe {
        idx = table_find_index_by_id(t, id);
    }

    if idx < 0 {
        unsafe {
            printf(c"delete failed: id not found: %d\n".as_ptr(), id);
        }
        return 0;
    }

    let idx_usize = idx as usize;

    unsafe {
        free((*(*t).arr.add(idx_usize)).name as *mut c_void);
    }

    let mut i = idx_usize;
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

    return 1;
}

unsafe fn print_student(p: *const Student) {
    unsafe {
        printf(
            c"id=%-4d name=%-12s score=%d\n".as_ptr(),
            (*p).id,
            (*p).name,
            (*p).score,
        );
    }
}

unsafe fn table_list_all(t: *mut StudentTable) {
    let len: size_t;
    let arr: *mut Student;

    unsafe {
        len = (*t).len;
        arr = (*t).arr;
        printf(c"students: %zu\n".as_ptr(), len);
    }

    let mut i: size_t = 0;
    while i < len {
        unsafe {
            print_student(arr.add(i));
        }
        i += 1;
    }
}

unsafe fn table_find_and_print(t: *mut StudentTable, id: c_int) {
    let idx: isize;
    unsafe {
        idx = table_find_index_by_id(t, id);
    }

    if idx < 0 {
        unsafe {
            printf(c"id not found: %d\n".as_ptr(), id);
        }
        return;
    }

    unsafe {
        print_student((*t).arr.add(idx as usize));
    }
}

unsafe extern "C" fn student_cmp_score(a: *const c_void, b: *const c_void) -> c_int {
    unsafe {
        let pa = a as *const Student;
        let pb = b as *const Student;

        if (*pa).score > (*pb).score {
            return -1;
        }
        if (*pa).score < (*pb).score {
            return 1;
        }
        if (*pa).id < (*pb).id {
            return -1;
        }
        if (*pa).id > (*pb).id {
            return 1;
        }
    }

    return 0;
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
            printf(c"stats: no students\n".as_ptr());
            return;
        }
    }

    let mut i: size_t = 0;
    let mut sum: c_int = 0;
    let mut best: c_int;
    let mut worst: c_int;
    let mut pass_count: c_int = 0;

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

        printf(c"count      = %zu\n".as_ptr(), (*t).len);
        printf(
            c"average    = %.2f\n".as_ptr(),
            sum as f64 / (*t).len as f64,
        );
        printf(c"best       = %d\n".as_ptr(), best);
        printf(c"worst      = %d\n".as_ptr(), worst);
        printf(c"pass_count = %d\n".as_ptr(), pass_count);
    }
}

unsafe fn seed_sample(t: *mut StudentTable) -> c_int {
    unsafe {
        if table_add_student(t, 1001, c"Ada".as_ptr(), 92) == 0 {
            return 0;
        }
        if table_add_student(t, 1002, c"Bob".as_ptr(), 75) == 0 {
            return 0;
        }
        if table_add_student(t, 1003, c"Cindy".as_ptr(), 58) == 0 {
            return 0;
        }
        if table_add_student(t, 1004, c"David".as_ptr(), 81) == 0 {
            return 0;
        }
    }

    return 1;
}

unsafe fn run_demo(t: *mut StudentTable) -> c_int {
    unsafe {
        // `c"..."` 是 C 字符串字面量，类型是 `&CStr`，可直接 `.as_ptr()` 传给 C 函数。
        printf(c"-- initial --\n".as_ptr());
        table_list_all(t);

        printf(c"\n-- find 1002 --\n".as_ptr());
        table_find_and_print(t, 1002);

        printf(c"\n-- add 1005 Eric 88 --\n".as_ptr());
        if table_add_student(t, 1005, c"Eric".as_ptr(), 88) == 0 {
            return 0;
        }
        table_list_all(t);

        printf(c"\n-- update 1002 Bobby 95 --\n".as_ptr());
        if table_update_student(t, 1002, c"Bobby".as_ptr(), 95) == 0 {
            return 0;
        }
        table_list_all(t);

        printf(c"\n-- delete 1003 --\n".as_ptr());
        if table_delete_student(t, 1003) == 0 {
            return 0;
        }
        table_list_all(t);

        printf(c"\n-- sort by score --\n".as_ptr());
        table_sort_by_score(t);
        table_list_all(t);

        printf(c"\n-- stats --\n".as_ptr());
        table_print_stats(t);
    }

    return 1;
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
        if seed_sample(&mut table) != 0 {
            run_demo(&mut table);
        }
        table_free_all(&mut table);
    }
}
