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
// 第 11 章则继续收紧“失败时怎么办”这件事：
// 找得到还是找不到，用 `Option<T>`；
// 成功还是失败，用 `Result<T, E>`；
// 而 `E` 本身也可以是带数据的枚举，把错误信息写进类型里。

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

enum StudentError {
    DuplicateId(i32),
    NotFound(i32),
    InvalidScore(i32),
    EmptyName,
}

fn table_as_slice(t: &StudentTable) -> &[Student] {
    t.students.as_slice()
}

fn student_error_message(err: &StudentError) -> String {
    match err {
        StudentError::DuplicateId(id) => format!("add failed: id already exists: {}", id),
        StudentError::NotFound(id) => format!("id not found: {}", id),
        StudentError::InvalidScore(score) => {
            format!("invalid score: {}, score must be in 0..=100", score)
        }
        StudentError::EmptyName => "name cannot be empty".to_string(),
    }
}

fn print_student_error(err: &StudentError) {
    println!("{}", student_error_message(err));
}

fn table_find_index_by_id(t: &StudentTable, id: i32) -> Option<usize> {
    let students = table_as_slice(t);
    let mut i = 0;

    while i < students.len() {
        if students[i].id == id {
            return Some(i);
        }
        i += 1;
    }

    None
}

fn table_find_student(t: &StudentTable, id: i32) -> Option<&Student> {
    match table_find_index_by_id(t, id) {
        Some(idx) => Some(&t.students[idx]),
        None => None,
    }
}

fn table_next_available_id(t: &StudentTable, start: i32) -> i32 {
    let mut id = start;

    loop {
        if table_find_index_by_id(t, id).is_none() {
            break id;
        }
        id += 1;
    }
}

fn validate_student_input(name: &str, score: i32) -> Result<(), StudentError> {
    if name.trim().is_empty() {
        return Err(StudentError::EmptyName);
    }
    if !(0..=100).contains(&score) {
        return Err(StudentError::InvalidScore(score));
    }

    Ok(())
}

fn table_add_student(
    t: &mut StudentTable,
    id: i32,
    name: &str,
    score: i32,
) -> Result<(), StudentError> {
    validate_student_input(name, score)?;
    if table_find_index_by_id(t, id).is_some() {
        return Err(StudentError::DuplicateId(id));
    }

    t.students.push(Student {
        id,
        name: name.to_string(),
        score,
    });
    Ok(())
}

fn table_update_student(
    t: &mut StudentTable,
    id: i32,
    new_name: &str,
    new_score: i32,
) -> Result<(), StudentError> {
    validate_student_input(new_name, new_score)?;

    match table_find_index_by_id(t, id) {
        Some(idx) => {
            let student = &mut t.students[idx];
            student.name = new_name.to_string();
            student.score = new_score;
            Ok(())
        }
        None => Err(StudentError::NotFound(id)),
    }
}

fn table_delete_student(t: &mut StudentTable, id: i32) -> Result<(), StudentError> {
    match table_find_index_by_id(t, id) {
        Some(idx) => {
            t.students.remove(idx);
            Ok(())
        }
        None => Err(StudentError::NotFound(id)),
    }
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

fn table_find_and_print(t: &StudentTable, id: i32) -> Result<(), StudentError> {
    if let Some(student) = table_find_student(t, id) {
        print_student(student);
        Ok(())
    } else {
        Err(StudentError::NotFound(id))
    }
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

fn seed_sample(t: &mut StudentTable) -> Result<(), StudentError> {
    table_add_student(t, 1001, "Ada", 92)?;
    table_add_student(t, 1002, "Bob", 75)?;
    table_add_student(t, 1003, "Cindy", 58)?;
    table_add_student(t, 1004, "David", 81)?;
    Ok(())
}

fn run_demo(t: &mut StudentTable) -> Result<(), StudentError> {
    println!("-- initial --");
    table_list_all(t);

    println!();
    println!("-- find 1002 --");
    table_find_and_print(t, 1002)?;

    println!();
    println!("-- find 9999 --");
    if let Err(err) = table_find_and_print(t, 9999) {
        print_student_error(&err);
    }

    println!();
    println!("-- next available id from 1001 --");
    let next_id = table_next_available_id(t, 1001);
    println!("next available id = {}", next_id);

    println!();
    println!("-- add 1005 Eric 88 --");
    table_add_student(t, 1005, "Eric", 88)?;
    table_list_all(t);

    println!();
    println!("-- update 1002 Bobby 95 --");
    table_update_student(t, 1002, "Bobby", 95)?;
    table_list_all(t);

    println!();
    println!("-- delete 1003 --");
    table_delete_student(t, 1003)?;
    table_list_all(t);

    println!();
    println!("-- add invalid student --");
    if let Err(err) = table_add_student(t, 1006, "", 120) {
        print_student_error(&err);
    }

    println!();
    println!("-- add invalid score --");
    if let Err(err) = table_add_student(t, 1006, "Frank", 120) {
        print_student_error(&err);
    }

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

    Ok(())
}

fn main() {
    let mut table = StudentTable {
        students: Vec::new(),
    };

    if let Err(err) = seed_sample(&mut table) {
        print_student_error(&err);
        return;
    }

    if let Err(err) = run_demo(&mut table) {
        print_student_error(&err);
    }
}
