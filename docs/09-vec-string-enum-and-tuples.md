# Vec、String、&str、枚举与元组：开始用 Rust 自己的方式表达数据

前几章我们做的事情，大多还是在“保留 C 风格骨架，逐步把接口改安全”。

这一章开始，要补几种 Rust 里最常见的数据表达方式：

- `Vec<T>`：动态数组
- `String`：拥有所有权的字符串
- `&str`：借来的字符串切片
- `enum`：有限几种状态
- 元组：临时打包几个值

把这几个放在一起讲，是因为它们都在回答同一个问题：

**这份数据到底该怎么表示，怎么传，怎么返回，才更自然？**

## `Vec<T>`：标准库版动态数组

如果你是从 C 过来的，那么 `Vec<T>` 可以先粗略理解成：

**标准库已经帮你封装好的 “arr + len + cap”。**

如果你还学过 C++，那它大致可以类比成 `std::vector`。

例如：

```rust
let mut scores = Vec::new();
scores.push(92);
scores.push(75);
scores.push(58);
```

如果你已经知道初始内容，也常常会直接写成：

```rust
let scores = vec![92, 75, 58];
```

这里的 `vec!` 不是函数，而是一个宏。你暂时不需要深究“宏”到底是什么，只需要先把它理解成：

**一种更短的 `Vec` 初始化写法。**

也就是说，下面两段代码想表达的事情很接近：

```rust
let mut scores = Vec::new();
scores.push(92);
scores.push(75);
scores.push(58);
```

```rust
let scores = vec![92, 75, 58];
```

前者更适合你想一步步看清“先创建，再 push”；后者更适合“我一开始就知道里面有哪些元素”。

它和我们前面手写的 `StudentTable` 很像，背后也会涉及容量、扩容、连续内存。

区别在于：

- 你不用自己手写 `realloc`
- 不用自己维护容量增长策略
- 不用自己处理释放

所以 `Vec<T>` 不是“神秘高级容器”，而是 Rust 把动态数组这件事做成了标准能力。

这一章里，我们终于把学生表底层真的改成了：

```rust
struct StudentTable {
    students: Vec<Student>,
}
```

也就是说，从这一章开始，`StudentTable` 不再自己维护：

- `arr`
- `len`
- `cap`

而是把这些事情交给 `Vec<Student>`。

对应地，新增学生也不再是“先扩容，再写指针偏移”，而是直接：

```rust
t.students.push(Student {
    id,
    name: name.to_string(),
    score,
});
```

删除学生则直接：

```rust
t.students.remove(idx);
```

这就是 `Vec<T>` 最直观的好处：

**你开始把注意力放回“我要加一个学生、删一个学生”，而不是“这块内存现在够不够、要不要自己 realloc”。**

## `String` 和 `&str`

这一节值得多讲一点，因为很多初学者第一次被 Rust 绊住，往往不是绊在所有权，而是绊在：

**“为什么字符串还分两种？”**

先看一个很典型的报错场景：

```rust
fn greet(name: String) {
    println!("hello, {}", name);
}

fn main() {
    let name = "Ada";
    greet(name);
}
```

这段代码不能通过编译。原因不是 `greet` 有什么问题，而是：

- `"Ada"` 的类型是 `&str`
- `greet` 要求的是 `String`

也就是说，Rust 不把“字符串字面量”和“拥有所有权、可增长的字符串”混在一起。

先把最核心的区别记住：

- `String`：拥有数据，通常在堆上，可增长、可修改
- `&str`：借用一段 UTF-8 字符串，通常只读

如果你从 C 的角度去理解，可以粗略记成：

- `String` 更像“自带长度和内存管理的字符串对象”
- `&str` 更像“带边界信息的只读字符串视图”

但它又不只是 `char *`。`&str` 本质上还是借用，因此它和前面的 `&T`、`&[T]` 是一条线上的概念。

### 字符串字面量其实就是 `&str`

例如：

```rust
let s = "hello";
```

这里 `s` 的类型其实就是 `&str`。

也就是说，像 `"hello"` 这样的字符串字面量，不是 `String`，而是：

- 在程序的只读区域里有一段固定内容
- 变量 `s` 只是借用了那段内容

这也是为什么字符串字面量天然不可改。

### `String` 到底是什么

Rust 在语言层面真正内建的“字符串本体”其实是 `str`，但它总是以借用形式 `&str` 出现。

而日常开发里最常用的拥有型字符串，是标准库提供的 `String`。

你可以这样创建它：

```rust
let s1 = String::from("hello");
let s2 = "world".to_string();
```

和 `&str` 相比，`String` 有两个很重要的特点：

- 它拥有那段文本的所有权
- 它可以增长和修改

例如：

```rust
let mut s = String::from("hello");
s.push(' ');
s.push_str("rust");
```

这也是为什么前几章里我们一直先用 C 风格字符串过渡，而到了这一章，开始把名字字段真的改成：

```rust
struct Student {
    id: i32,
    name: String,
    score: i32,
}
```

也就是说，学生名字现在是 Rust 自己拥有的字符串，不再是 `char *` 风格的裸指针。

### `String` 和 `&str` 怎么转换

从 `&str` 变成 `String` 很常见：

```rust
let a = String::from("hello");
let b = "hello".to_string();
```

从 `String` 变成 `&str` 更常见，而且通常很自然：

```rust
let s = String::from("hello");

print_str(&s);
print_str(&s[..]);
print_str(s.as_str());

fn print_str(text: &str) {
    println!("{}", text);
}
```

其中：

- `&s` 是最常见写法
- `&s[..]` 明确地取整个字符串切片
- `s.as_str()` 则是显式拿到 `&str`

Rust 会帮你把 `&String` 自动当成 `&str` 来用，所以接口设计里常常优先写 `&str`，这样更灵活。

### 字符串切片

前一章我们已经讲过切片，这里把它落到字符串上。

```rust
let s = String::from("hello world");

let hello = &s[0..5];
let world = &s[6..11];
```

这里的 `hello` 和 `world` 类型都是 `&str`。

语法还是一样：

- `a..b` 是左闭右开
- `..b` 表示从开头到 `b`
- `a..` 表示从 `a` 到结尾
- `..` 表示整段

例如：

```rust
let s = String::from("hello");

let a = &s[..2];
let b = &s[2..];
let c = &s[..];
```

### 为什么字符串切片要格外小心

因为 Rust 字符串是 UTF-8 编码，而 UTF-8 的一个字符可能占 1 到 4 个字节。

所以字符串切片用的虽然是“索引区间”，但这个索引本质上是**字节位置**，不是“第几个字符”。

例如：

```rust
let s = "中国人";
let x = &s[0..3];
```

这段是合法的，因为 `"中"` 正好占 3 个字节。

但如果你写：

```rust
let s = "中国人";
let x = &s[0..2];
```

运行时就会 panic，因为 `2` 落在 `"中"` 这个字符的内部，不是合法的 UTF-8 字符边界。

对 C 程序员来说，这里最值得建立的直觉是：

**Rust 字符串不是“随便按字节切一刀就完事”的字符数组。**

### 为什么 `String` 不能直接按下标取字符

很多人会自然地写出：

```rust
let s = String::from("hello");
let ch = s[0];
```

Rust 不允许这样做。

主要有两个原因：

1. 字符串底层存的是 UTF-8 字节，不是定长字符数组
2. “第 0 个字符”并不总能在 O(1) 时间直接定位

例如 `"hello"` 里每个字符都是 1 字节，按下标想问题似乎没毛病；但 `"中国人"` 里每个汉字是 3 字节，如果 `s[0]` 返回第一个字节，那没有意义；如果返回第一个字符，那又不再是简单的常数时间访问。

所以 Rust 干脆不让你把 `String` 当成“可随机下标访问的字符数组”。

### 那怎么遍历字符串

如果你想按字符遍历，可以用：

```rust
for ch in "中国人".chars() {
    println!("{}", ch);
}
```

如果你想按字节遍历，可以用：

```rust
for b in "中国人".bytes() {
    println!("{}", b);
}
```

这两种方式表达的意思完全不同：

- `chars()` 看的是 Unicode 字符
- `bytes()` 看的是底层 UTF-8 字节

### 常见字符串操作

`String` 既然是拥有型、可变字符串，那日常操作就离不开“追加、替换、清空”。

先看最常用的追加：

```rust
let mut s = String::from("hello");
s.push(' ');
s.push_str("rust");
```

连接字符串时，也常见：

```rust
let s1 = String::from("hello");
let s2 = String::from("rust");
let s3 = s1 + " " + &s2;
```

不过这里要注意，`+` 会拿走左边那个 `String` 的所有权，所以很多时候更推荐：

```rust
let s1 = "hello";
let s2 = "rust";
let s3 = format!("{} {}", s1, s2);
```

`format!` 更直观，也不容易让初学者在所有权上绕进去。

替换和清空也很常见：

```rust
let mut s = String::from("I like rust");
let s2 = s.replace("rust", "Rust");
s.clear();
```

这里：

- `replace` 返回一个新字符串
- `clear` 直接清空原字符串

### 回到当前示例：为什么接口更适合写成 `&str`

这一章在 `main.rs` 里的一个关键改动，就是新增、更新接口直接写成了：

```rust
fn table_add_student(t: &mut StudentTable, id: i32, name: &str, score: i32) -> bool
fn table_update_student(t: &mut StudentTable, id: i32, new_name: &str, new_score: i32) -> bool
```

也就是说：

- 调用者直接传 Rust 最自然的 `&str`
- 需要保存时，在函数内部再转成 `String`

这就是很典型的 Rust 写法：

**高层接口尽量自然，真正拥有数据的地方再接手所有权。**

例如我们现在可以直接这样调用：

```rust
table_add_student(t, 1001, "Ada", 92)
```

而在函数内部，则会把借来的 `&str` 转成真正要存进结构体里的 `String`：

```rust
name: name.to_string()
```

这背后的设计想法很简单：

- 如果函数只是“读一个字符串参数”，优先考虑 `&str`
- 如果函数要“拥有并保存这段字符串”，再考虑 `String`

这比把接口直接写死成 `String` 更灵活，因为：

- 字符串字面量可以传
- `String` 也可以借成 `&str` 来传
- 调用者不一定非要为了调用你这个函数，额外分配一个新 `String`

## 枚举：不要总拿整数硬凑状态

在 C 里，大家很容易这样表达分类：

- `0` 表示失败
- `1` 表示成功
- `2` 表示部分成功

或者：

- `85` 分以上算优秀
- `60` 到 `84` 算及格
- 其他算不及格

Rust 更鼓励你把“有限几种状态”写成 `enum`：

```rust
enum ScoreLevel {
    Excellent,
    Pass,
    Fail,
}
```

这样比“用几个整数约定含义”更直接。类型本身就已经说明：这里只有这几种可能。

在这一章里，我们新增了：

```rust
fn score_level(score: i32) -> ScoreLevel
```

它把原本散落在 if/else 里的分类逻辑，收束成了一个明确的枚举值。

## 元组：临时把几个值打包

如果你只是想把几个值临时一起返回，但又还不值得专门定义一个新结构体，那么元组很合适。

例如：

```rust
let stats = (5, 81.20, 95, 58, 4);
```

它可以表示：

- 总人数
- 平均分
- 最高分
- 最低分
- 及格人数

在 `main.rs` 里，这一章把统计函数拆成了：

```rust
fn table_stats_tuple(t: &StudentTable) -> (usize, f64, i32, i32, i32)
```

然后在打印时再解包：

```rust
let (count, average, best, worst, pass_count) = table_stats_tuple(t);
```

这种写法的重点不是“元组多高级”，而是：

**当几个值天然属于同一次计算结果时，元组可以让返回值更紧凑。**

## 回到 `main.rs`：这一章真正落地了什么

这一章不再只是“在 C 风格底层外面包一层 Rust 接口”，而是真的把底层也换掉了。

现在的核心结构已经变成：

```rust
struct Student {
    id: i32,
    name: String,
    score: i32,
}

struct StudentTable {
    students: Vec<Student>,
}
```

也就是说，这一章真正落地了三件事：

1. 学生表底层从手写动态数组改成 `Vec<Student>`
2. 学生姓名从 C 字符串改成 `String`
3. 对外接口统一用 `&str` 作为输入

在这个基础上，前一章引入的切片视图也还保留下来了，只是实现变得非常直接：

```rust
fn table_as_slice(t: &StudentTable) -> &[Student] {
    t.students.as_slice()
}
```

这点很值得注意：

**Vec 和切片不是对立关系。Vec 负责拥有数据，切片负责借用数据。**

所以我们现在的代码其实正好把这两章串起来了：

- 第 8 章讲“怎么借一段连续数据”
- 第 9 章讲“这段连续数据由谁来拥有”

最关键的新函数之一是：

```rust
fn table_collect_summaries(t: &StudentTable) -> Vec<(i32, String, i32, ScoreLevel)>
```

它返回的是一批“Rust 化”的结果：

- `i32`：学号
- `String`：拥有所有权的名字
- `i32`：分数
- `ScoreLevel`：分数等级

也就是说，现在连底层也是 Rust 风格的了，上层拿到的结果自然就更统一。

这正是本章想让你建立的感觉：

**Rust 不一定要求你一夜之间推翻旧代码，但一旦时机到了，像 `Vec` 和 `String` 这样的标准类型，确实能把很多底层细节整个收走。**

## 小结

- `Vec<T>` 是 Rust 标准库提供的动态数组
- `String` 表示拥有所有权的字符串
- `&str` 表示借来的字符串切片
- `enum` 适合表达有限几种状态
- 元组适合临时打包一组返回值
- 这一章在 [`src/main.rs`](../src/main.rs) 里的重点，是把底层存储真的切到 `Vec<Student>`，并让 `String` / `&str` 在接口和数据结构里都落地

## 课后作业

建议你新开一个临时项目，例如：

```bash
cargo new ch09_homework
```

然后把下面这些小片段分别贴进去，先运行、看报错，再自己修好。

1. 这段代码为什么不能通过编译？把它修好。

```rust
fn main() {
    let name = "Ada";
    print_name(name);
}

fn print_name(name: String) {
    println!("{}", name);
}
```

2. 这段代码为什么会报错？把它修好，并观察 `Vec` 的长度到底应该怎么取。

```rust
fn main() {
    let scores = vec![90, 80, 70];
    println!("{}", scores.len);
}
```

3. 这段代码里，`match` 为什么不完整？把它修好。

```rust
enum Level {
    High,
    Medium,
    Low,
}

fn level_name(level: Level) -> &'static str {
    match level {
        Level::High => "high",
        Level::Medium => "medium",
    }
}
```

4. 这段代码为什么会报错？把它修好，并观察元组字段该怎么访问。

```rust
fn main() {
    let student = ("Ada".to_string(), 92);
    println!("{}", student.name);
}
```

5. 这段代码能不能通过编译？如果不能，应该怎么改？

```rust
fn main() {
    let names = vec!["Ada", "Bob", "Cindy"];
    let first: String = names[0];
    println!("{}", first);
}
```
