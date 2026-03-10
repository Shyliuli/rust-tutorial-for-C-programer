use std::cmp::Ordering;

// 这份代码一开始故意写得很接近 C，方便和根目录下的 `student.c` 对照阅读。
// 但从第 4 章开始，我们会做一次次小步改造：
// 第 4 章把输出从 `printf` 切到 `println!`；
// 第 5 章开始用更自然的绑定、解构和遮蔽；
// 第 6 章把内部整数和布尔类型改得更 Rust 一些；
// 第 7 章把主要接口收紧成 `&T` / `&mut T`；
// 第 8 章把“连续一段 Student”借成切片 `&[Student]`；
// 第 9 章则终于把底层动态数组也换掉：
// 不再手写 `arr + len + cap`，而是直接使用 `Vec<Student>`；
// 学生姓名也不再保存成 C 字符串，而是改成 Rust 的 `String`；
// 对外接口则优先接收 `&str`，在需要保存时再转换成 `String`。
// 第 10 章则开始把注意力转到流程控制本身：
// `if/else` 负责做条件分支，`while`/`for`/`loop` 负责不同风格的循环，
// `match` 则让“按模式分情况处理”写得更直接。

struct Student {
    id: i32,
    name: String,
    score: i32,
}

struct StudentTable {
    students: Vec<Student>,
}

enum ScoreLevel {
    Excellent,
    Pass,
    Fail,
}

fn table_as_slice(t: &StudentTable) -> &[Student] {
    t.students.as_slice()
}

// 这里继续保留 `isize`，是为了和前面几章的“找不到返回 -1”保持连贯。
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
fn table_next_available_id(t: &StudentTable, start: i32) -> i32 {
    let mut id = start;

    loop {
        if table_find_index_by_id(t, id) < 0 {
            break id;
        }
        id += 1;
    }
}

fn table_add_student(t: &mut StudentTable, id: i32, name: &str, score: i32) -> bool {
    if table_find_index_by_id(t, id) >= 0 {
        println!("add failed: id already exists: {}", id);
        return false;
    }

    t.students.push(Student {
        id,
        name: name.to_string(),
        score,
    });
    true
}

fn table_update_student(t: &mut StudentTable, id: i32, new_name: &str, new_score: i32) -> bool {
    let idx = table_find_index_by_id(t, id);
    if idx < 0 {
        println!("update failed: id not found: {}", id);
        return false;
    }

    let idx = idx as usize;
    let student = &mut t.students[idx];
    student.name = new_name.to_string();
    student.score = new_score;
    true
}

fn table_delete_student(t: &mut StudentTable, id: i32) -> bool {
    let idx = table_find_index_by_id(t, id);
    if idx < 0 {
        println!("delete failed: id not found: {}", id);
        return false;
    }

    t.students.remove(idx as usize);
    true
}

fn print_student(p: &Student) {
    let (id, name, score) = (p.id, &p.name, p.score);
    println!("id={:<4} name={:<12} score={}", id, name, score);
}

fn table_list_all(t: &StudentTable) {
    let students = table_as_slice(t);
    println!("students: {}", students.len());

    for student in students {
        print_student(student);
    }
}

fn table_find_and_print(t: &StudentTable, id: i32) {
    let idx = table_find_index_by_id(t, id);
    if idx < 0 {
        println!("id not found: {}", id);
        return;
    }

    print_student(&t.students[idx as usize]);
}

fn score_level(score: i32) -> ScoreLevel {
    match score {
        s if s >= 85 => ScoreLevel::Excellent,
        s if s >= 60 => ScoreLevel::Pass,
        _ => ScoreLevel::Fail,
    }
}

fn score_level_name(level: &ScoreLevel) -> &'static str {
    match level {
        ScoreLevel::Excellent => "excellent",
        ScoreLevel::Pass => "pass",
        ScoreLevel::Fail => "fail",
    }
}

fn student_summary(p: &Student) -> (i32, String, i32, ScoreLevel) {
    (p.id, p.name.clone(), p.score, score_level(p.score))
}

fn table_collect_summaries(t: &StudentTable) -> Vec<(i32, String, i32, ScoreLevel)> {
    let students = table_as_slice(t);
    let mut summaries = Vec::new();

    for student in students {
        summaries.push(student_summary(student));
    }

    summaries
}

fn student_cmp_score(a: &Student, b: &Student) -> Ordering {
    if a.score > b.score {
        return Ordering::Less;
    }
    if a.score < b.score {
        return Ordering::Greater;
    }
    if a.id < b.id {
        return Ordering::Less;
    }
    if a.id > b.id {
        return Ordering::Greater;
    }

    Ordering::Equal
}

fn table_sort_by_score(t: &mut StudentTable) {
    t.students.sort_by(student_cmp_score);
}

fn table_print_stats(t: &StudentTable) {
    let students = table_as_slice(t);
    if students.is_empty() {
        println!("stats: no students");
        return;
    }

    let (count, average, best, worst, pass_count) = table_stats_tuple(t);
    println!("count      = {}", count);
    println!("average    = {:.2}", average);
    println!("best       = {}", best);
    println!("worst      = {}", worst);
    println!("pass_count = {}", pass_count);
    table_print_level_counts(t);
}

fn table_stats_tuple(t: &StudentTable) -> (usize, f64, i32, i32, i32) {
    let students = table_as_slice(t);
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

    (
        students.len(),
        sum as f64 / students.len() as f64,
        best,
        worst,
        pass_count,
    )
}

fn table_print_level_counts(t: &StudentTable) {
    let students = table_as_slice(t);
    let mut excellent = 0;
    let mut pass = 0;
    let mut fail = 0;

    for student in students {
        match score_level(student.score) {
            ScoreLevel::Excellent => excellent += 1,
            ScoreLevel::Pass => pass += 1,
            ScoreLevel::Fail => fail += 1,
        }
    }

    println!("excellent  = {}", excellent);
    println!("pass       = {}", pass);
    println!("fail       = {}", fail);
}

fn print_student_summaries(items: &[(i32, String, i32, ScoreLevel)]) {
    for item in items {
        let id = item.0;
        let name = &item.1;
        let score = item.2;
        let level = &item.3;
        println!(
            "id={:<4} name={:<12} score={} level={}",
            id,
            name,
            score,
            score_level_name(level)
        );
    }
}

fn seed_sample(t: &mut StudentTable) -> bool {
    if !table_add_student(t, 1001, "Ada", 92) {
        return false;
    }
    if !table_add_student(t, 1002, "Bob", 75) {
        return false;
    }
    if !table_add_student(t, 1003, "Cindy", 58) {
        return false;
    }
    if !table_add_student(t, 1004, "David", 81) {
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
    println!("-- next available id from 1001 --");
    let next_id = table_next_available_id(t, 1001);
    println!("next available id = {}", next_id);

    println!();
    println!("-- add 1005 Eric 88 --");
    if !table_add_student(t, 1005, "Eric", 88) {
        return false;
    }
    table_list_all(t);

    println!();
    println!("-- update 1002 Bobby 95 --");
    if !table_update_student(t, 1002, "Bobby", 95) {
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
    println!("-- rust summaries --");
    let summaries = table_collect_summaries(t);
    print_student_summaries(&summaries);

    println!();
    println!("-- stats --");
    table_print_stats(t);

    true
}

fn main() {
    let mut table = StudentTable {
        students: Vec::new(),
    };

    if seed_sample(&mut table) {
        let _ = run_demo(&mut table);
    }
}
