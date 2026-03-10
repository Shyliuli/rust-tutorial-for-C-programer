fn main() {
    let language = "Rust";
    let chapter = 4;
    let learner = "Ada";
    let score = 95;
    let average = 89.5;

    println!("Hello, world!");
    println!("欢迎来到 {language} 编程世界！");
    println!("现在进入第 {chapter} 章：认识 println!");

    println!();
    println!("学生信息：");
    println!("name = {learner}, score = {score}");

    println!();
    println!("格式化示例：");
    println!("默认输出: score = {score}");
    println!("右对齐:   score = {:>6}", score);
    println!("补零输出: score = {:0>6}", score);
    println!("保留一位小数: average = {:.1}", average);

    println!();
    println!("在 Rust 中，println! 会自动换行。");
}
