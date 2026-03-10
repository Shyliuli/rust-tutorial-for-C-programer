use std::cmp::Ordering;
use std::fmt;

// 这份代码一开始故意写得很接近 C，方便和根目录下的 `student.c` 对照阅读。
// 但从第 4 章开始，我们会做一次次小步改造：
// 第 4 章把输出从 `printf` 切到 `println!`；
// 第 5 章开始用更自然的绑定、解构和遮蔽；
// 第 6 章把内部整数和布尔类型改得更 Rust 一些；
// 第 7 章把主要接口收紧成 `&T` / `&mut T`；
// 第 8 章把”连续一段 Student”借成切片 `&[Student]`；
// 第 9 章则终于把底层动态数组也换掉：
// 不再手写 `arr + len + cap`，而是直接使用 `Vec<Student>`；
// 学生姓名也不再保存成 C 字符串，而是改成 Rust 的 `String`；
// 对外接口则优先接收 `&str`，在需要保存时再转换成 `String`。
// 第 10 章则开始把注意力转到流程控制本身：
// `if/else` 负责做条件分支，`while`/`for`/`loop` 负责不同风格的循环，
// `match` 则让”按模式分情况处理”写得更直接。
// 第 11 章则继续收紧”失败时怎么办”这件事：
// 找得到还是找不到，用 `Option<T>`；
// 成功还是失败，用 `Result<T, E>`；
// 而 `E` 本身也可以是带数据的枚举，把错误信息写进类型里。
// 第 12 章则继续改造程序的组织方式：
// 不再把 `Student` / `StudentTable` 仅仅当成”装字段的袋子”，
// 而是开始用 `impl` 把和它们强相关的行为收回类型自己身上，
// 让代码从”一堆自由函数”继续往”数据和行为放在一起”的方向靠拢。
// 第 13 章则引入泛型和 Trait：
// 定义 `Printable` trait 统一打印接口；
// 为类型实现标准 trait（Debug、Clone、Display）；
// 为 `Student` 实现 `PartialOrd` 和 `PartialEq`，让排序和比较更自然；
// 用泛型函数 `print_all` 替代重复的打印逻辑。

// 定义 Printable trait：统一打印接口
trait Printable {
    fn print(&self);
}

#[derive(Debug, Clone)]
struct Student {
    id: i32,
    name: String,
    score: i32,
}

#[derive(Debug, Clone)]
struct StudentTable {
    students: Vec<Student>,
}

#[derive(Debug, Clone)]
struct StudentSummary {
    id: i32,
    name: String,
    score: i32,
    level: ScoreLevel,
}

#[derive(Debug, Clone)]
struct TableStats {
    count: usize,
    average: f64,
    best: i32,
    worst: i32,
    pass_count: i32,
    excellent_count: i32,
    pass_level_count: i32,
    fail_count: i32,
}

#[derive(Debug, Clone)]
enum ScoreLevel {
    Excellent,
    Pass,
    Fail,
}

#[derive(Debug, Clone)]
enum StudentError {
    DuplicateId(i32),
    NotFound(i32),
    InvalidScore(i32),
    EmptyName,
}

impl ScoreLevel {
    fn from_score(score: i32) -> Self {
        match score {
            s if s >= 85 => Self::Excellent,
            s if s >= 60 => Self::Pass,
            _ => Self::Fail,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Excellent => "excellent",
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }
}

impl StudentError {
    fn message(&self) -> String {
        match self {
            Self::DuplicateId(id) => format!("add failed: id already exists: {}", id),
            Self::NotFound(id) => format!("id not found: {}", id),
            Self::InvalidScore(score) => {
                format!("invalid score: {}, score must be in 0..=100", score)
            }
            Self::EmptyName => "name cannot be empty".to_string(),
        }
    }
}

// 为 StudentError 实现 Display trait
impl fmt::Display for StudentError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

// 为 StudentError 实现 Printable trait
impl Printable for StudentError {
    fn print(&self) {
        println!("{}", self);
    }
}

impl Student {
    fn validate_input(name: &str, score: i32) -> Result<(), StudentError> {
        if name.trim().is_empty() {
            return Err(StudentError::EmptyName);
        }
        if !(0..=100).contains(&score) {
            return Err(StudentError::InvalidScore(score));
        }

        Ok(())
    }

    fn new(id: i32, name: &str, score: i32) -> Result<Self, StudentError> {
        Self::validate_input(name, score)?;
        Ok(Self {
            id,
            name: name.to_string(),
            score,
        })
    }

    fn update(&mut self, new_name: &str, new_score: i32) -> Result<(), StudentError> {
        Self::validate_input(new_name, new_score)?;
        self.name = new_name.to_string();
        self.score = new_score;
        Ok(())
    }

    fn level(&self) -> ScoreLevel {
        ScoreLevel::from_score(self.score)
    }

    fn summary(&self) -> StudentSummary {
        StudentSummary::from_student(self)
    }
}

// 为 Student 实现 Printable trait
impl Printable for Student {
    fn print(&self) {
        println!(
            "id={:<4} name={:<12} score={}",
            self.id, self.name, self.score
        );
    }
}

// 为 Student 实现 PartialEq：按 id 判断相等
impl PartialEq for Student {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

// 为 Student 实现 PartialOrd：按分数降序，分数相同按 id 升序
impl PartialOrd for Student {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match other.score.cmp(&self.score) {
            Ordering::Equal => Some(self.id.cmp(&other.id)),
            other_order => Some(other_order),
        }
    }
}

impl Student {
    // 保留 compare_by_score 用于 sort_by
    fn compare_by_score(a: &Self, b: &Self) -> Ordering {
        a.partial_cmp(b).unwrap()
    }
}

impl StudentSummary {
    fn from_student(student: &Student) -> Self {
        Self {
            id: student.id,
            name: student.name.clone(),
            score: student.score,
            level: student.level(),
        }
    }
}

// 为 StudentSummary 实现 Printable trait
impl Printable for StudentSummary {
    fn print(&self) {
        println!(
            "id={:<4} name={:<12} score={} level={}",
            self.id,
            self.name,
            self.score,
            self.level.name()
        );
    }
}

impl TableStats {
    fn from_students(students: &[Student]) -> Option<Self> {
        if students.is_empty() {
            return None;
        }

        let mut sum = 0;
        let mut best = students[0].score;
        let mut worst = students[0].score;
        let mut pass_count = 0;
        let mut excellent_count = 0;
        let mut pass_level_count = 0;
        let mut fail_count = 0;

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

            match students[i].level() {
                ScoreLevel::Excellent => excellent_count += 1,
                ScoreLevel::Pass => pass_level_count += 1,
                ScoreLevel::Fail => fail_count += 1,
            }

            i += 1;
        }

        Some(Self {
            count: students.len(),
            average: sum as f64 / students.len() as f64,
            best,
            worst,
            pass_count,
            excellent_count,
            pass_level_count,
            fail_count,
        })
    }
}

// 为 TableStats 实现 Printable trait
impl Printable for TableStats {
    fn print(&self) {
        println!("count      = {}", self.count);
        println!("average    = {:.2}", self.average);
        println!("best       = {}", self.best);
        println!("worst      = {}", self.worst);
        println!("pass_count = {}", self.pass_count);
        println!("excellent  = {}", self.excellent_count);
        println!("pass       = {}", self.pass_level_count);
        println!("fail       = {}", self.fail_count);
    }
}

// 泛型函数：打印任何实现了 Printable trait 的类型的切片
fn print_all<T: Printable>(items: &[T]) {
    for item in items {
        item.print();
    }
}

impl StudentTable {
    fn new() -> Self {
        Self {
            students: Vec::new(),
        }
    }

    fn as_slice(&self) -> &[Student] {
        self.students.as_slice()
    }

    fn find_index_by_id(&self, id: i32) -> Option<usize> {
        let students = self.as_slice();
        let mut i = 0;

        while i < students.len() {
            if students[i].id == id {
                return Some(i);
            }
            i += 1;
        }

        None
    }

    fn find_student(&self, id: i32) -> Option<&Student> {
        match self.find_index_by_id(id) {
            Some(idx) => Some(&self.students[idx]),
            None => None,
        }
    }

    fn next_available_id(&self, start: i32) -> i32 {
        let mut id = start;

        loop {
            if self.find_index_by_id(id).is_none() {
                break id;
            }
            id += 1;
        }
    }

    fn add_student(&mut self, id: i32, name: &str, score: i32) -> Result<(), StudentError> {
        if self.find_index_by_id(id).is_some() {
            return Err(StudentError::DuplicateId(id));
        }

        self.students.push(Student::new(id, name, score)?);
        Ok(())
    }

    fn update_student(
        &mut self,
        id: i32,
        new_name: &str,
        new_score: i32,
    ) -> Result<(), StudentError> {
        match self.find_index_by_id(id) {
            Some(idx) => self.students[idx].update(new_name, new_score),
            None => Err(StudentError::NotFound(id)),
        }
    }

    fn delete_student(&mut self, id: i32) -> Result<(), StudentError> {
        match self.find_index_by_id(id) {
            Some(idx) => {
                self.students.remove(idx);
                Ok(())
            }
            None => Err(StudentError::NotFound(id)),
        }
    }

    fn list_all(&self) {
        let students = self.as_slice();
        println!("students: {}", students.len());

        // 使用泛型函数 print_all
        print_all(students);
    }

    fn find_and_print(&self, id: i32) -> Result<(), StudentError> {
        if let Some(student) = self.find_student(id) {
            student.print();
            Ok(())
        } else {
            Err(StudentError::NotFound(id))
        }
    }

    fn collect_summaries(&self) -> Vec<StudentSummary> {
        let students = self.as_slice();
        let mut summaries = Vec::new();

        for student in students {
            summaries.push(student.summary());
        }

        summaries
    }

    fn sort_by_score(&mut self) {
        self.students.sort_by(Student::compare_by_score);
    }

    fn stats(&self) -> Option<TableStats> {
        TableStats::from_students(self.as_slice())
    }

    fn print_stats(&self) {
        match self.stats() {
            Some(stats) => stats.print(),
            None => println!("stats: no students"),
        }
    }

    fn seed_sample(&mut self) -> Result<(), StudentError> {
        self.add_student(1001, "Ada", 92)?;
        self.add_student(1002, "Bob", 75)?;
        self.add_student(1003, "Cindy", 58)?;
        self.add_student(1004, "David", 81)?;
        Ok(())
    }

    fn run_demo(&mut self) -> Result<(), StudentError> {
        println!("-- initial --");
        self.list_all();

        println!();
        println!("-- find 1002 --");
        self.find_and_print(1002)?;

        println!();
        println!("-- find 9999 --");
        if let Err(err) = self.find_and_print(9999) {
            err.print();
        }

        println!();
        println!("-- next available id from 1001 --");
        let next_id = self.next_available_id(1001);
        println!("next available id = {}", next_id);

        println!();
        println!("-- add 1005 Eric 88 --");
        self.add_student(1005, "Eric", 88)?;
        self.list_all();

        println!();
        println!("-- update 1002 Bobby 95 --");
        self.update_student(1002, "Bobby", 95)?;
        self.list_all();

        println!();
        println!("-- delete 1003 --");
        self.delete_student(1003)?;
        self.list_all();

        println!();
        println!("-- add invalid student --");
        if let Err(err) = self.add_student(1006, "", 120) {
            err.print();
        }

        println!();
        println!("-- add invalid score --");
        if let Err(err) = self.add_student(1006, "Frank", 120) {
            err.print();
        }

        println!();
        println!("-- sort by score --");
        self.sort_by_score();
        self.list_all();

        println!();
        println!("-- rust summaries --");
        let summaries = self.collect_summaries();
        // 使用泛型函数 print_all
        print_all(&summaries);

        println!();
        println!("-- stats --");
        self.print_stats();

        Ok(())
    }
}

fn main() {
    let mut table = StudentTable::new();

    if let Err(err) = table.seed_sample() {
        err.print();
        return;
    }

    if let Err(err) = table.run_demo() {
        err.print();
    }
}
