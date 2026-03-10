# 泛型与 Trait：代码复用的两种手法

## 为什么需要泛型和 Trait

前面几章我们已经把代码组织成了面向对象的风格，但还有一个问题没有解决：

**如何写出能适用于多种类型的代码？**

### C 语言的困境

在 C 语言中，如果你想写一个"找最大值"的函数：

```c
int max_int(int a, int b) {
    return a > b ? a : b;
}

float max_float(float a, float b) {
    return a > b ? a : b;
}

// 每种类型都要写一遍...
```

或者用宏：

```c
#define MAX(a, b) ((a) > (b) ? (a) : (b))
// 但没有类型检查，容易出错
```

或者用 `void*`：

```c
void* max(void* a, void* b, int (*cmp)(void*, void*)) {
    // 失去了类型安全
}
```

### Rust 的解决方案

Rust 提供两种机制来实现代码复用：

- **泛型（Generics）** - 让函数、结构体能适用于多种类型
- **Trait** - 定义类型的共同行为，类似接口

**本章目标：**

- 理解泛型如何让代码适用于多种类型
- 理解 Trait 如何定义共同行为
- 学会用 Trait 约束泛型
- 为自己的类型实现标准 Trait

## 泛型：参数化类型

### 从一个问题开始

假设你想写一个函数，找出两个数中较大的那个：

```rust
fn max_i32(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

fn max_f64(a: f64, b: f64) -> f64 {
    if a > b {
        a
    } else {
        b
    }
}
```

这和 C 语言的困境一样：每种类型都要写一遍。

### 泛型函数的尝试

让我们尝试用泛型：

```rust
fn max<T>(a: T, b: T) -> T {
    if a > b {  // 编译错误！
        a
    } else {
        b
    }
}
```

**编译器会报错：**

```
error[E0369]: binary operation `>` cannot be applied to type `T`
```

**为什么？** 因为不是所有类型都能用 `>` 比较。比如：

- `i32` 可以比较
- `String` 可以比较
- 但你自定义的 `Student` 类型呢？编译器不知道怎么比较

**对 C 开发者的说明：**

- `<T>` 是类型参数，类似 C++ 的模板参数
- 但 Rust 会在编译时检查 `T` 是否真的能做你想做的操作
- 不像 C 的宏那样盲目替换，也不像 `void*` 那样丢失类型信息

### 泛型结构体

泛型不仅能用在函数上，也能用在结构体上：

```rust
struct Point<T> {
    x: T,
    y: T,
}

// 使用
let int_point = Point { x: 5, y: 10 };        // Point<i32>
let float_point = Point { x: 1.0, y: 4.0 };   // Point<f64>
```

**编译器会为每种具体类型生成专门的代码：**

- `Point<i32>` 是一个类型
- `Point<f64>` 是另一个类型
- 它们在编译后是完全独立的

**多个类型参数：**

如果 x 和 y 可以是不同类型：

```rust
struct Point<T, U> {
    x: T,
    y: U,
}

let point = Point { x: 5, y: 4.0 };  // Point<i32, f64>
```

**对 C 开发者的说明：**

- 这类似 C++ 的模板类
- 但 Rust 的泛型更安全，编译器会检查所有操作是否合法
- 运行时没有额外开销（零成本抽象）

### 泛型方法

为泛型结构体实现方法：

```rust
impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }

    fn x(&self) -> &T {
        &self.x
    }
}

// 使用
let point = Point::new(5, 10);
println!("x = {}", point.x());
```

**注意 `impl<T>` 的写法：**

- `impl<T>` 声明这是一个泛型实现
- `Point<T>` 表示为哪个类型实现方法
- 方法内部可以使用 `T`

**只为特定类型实现方法：**

```rust
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// 只有 Point<f64> 有这个方法
let point = Point { x: 3.0, y: 4.0 };
println!("Distance: {}", point.distance_from_origin());  // 5.0
```

## Trait：定义共同行为

### 什么是 Trait

回到之前的 `max` 函数问题。我们需要告诉编译器："T 必须是能比较大小的类型"。

这就是 Trait 的作用：**定义类型应该具有的行为**。

**对 C 开发者的说明：**

- Trait 类似 C++ 的纯虚函数接口
- 类似 Java 的 interface
- 但更灵活：可以为已存在的类型实现 Trait
- 不需要继承体系

### 定义 Trait

```rust
trait Printable {
    fn print(&self);
}
```

这定义了一个"可打印"的行为：任何实现了 `Printable` 的类型都必须有 `print` 方法。

### 为类型实现 Trait

```rust
struct Student {
    id: i32,
    name: String,
    score: i32,
}

impl Printable for Student {
    fn print(&self) {
        println!("id={:<4} name={:<12} score={}",
                 self.id, self.name, self.score);
    }
}

struct Teacher {
    name: String,
    subject: String,
}

impl Printable for Teacher {
    fn print(&self) {
        println!("Teacher: {} ({})", self.name, self.subject);
    }
}
```

**关键点：**

- `impl Trait for Type` 的语法
- 不同类型可以用不同方式实现同一个 Trait
- 只要实现了 Trait，就可以调用 Trait 定义的方法

### Trait 作为参数

现在我们可以写一个通用的打印函数：

```rust
fn print_item(item: &impl Printable) {
    item.print();
}

// 使用
let student = Student { id: 1001, name: "Ada".to_string(), score: 92 };
let teacher = Teacher { name: "Bob".to_string(), subject: "Math".to_string() };

print_item(&student);  // 调用 Student 的 print
print_item(&teacher);  // 调用 Teacher 的 print
```

**`&impl Printable` 的含义：**

- 接受任何实现了 `Printable` trait 的类型的引用
- 编译器会检查传入的类型是否真的实现了 `Printable`

**等价写法（Trait bound）：**

```rust
fn print_item<T: Printable>(item: &T) {
    item.print();
}
```

这两种写法是等价的：

- `&impl Printable` - 更简洁，适合简单情况
- `<T: Printable>` - 更灵活，适合复杂情况

## Trait 约束：让泛型更有用

现在我们可以修复之前的 `max` 函数了：

```rust
use std::cmp::PartialOrd;

fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}
```

**`T: PartialOrd` 的含义：**

- `T` 必须实现 `PartialOrd` trait
- `PartialOrd` 提供了 `>`、`<`、`>=`、`<=` 等比较操作
- 这样编译器就知道 `T` 可以比较

**使用：**

```rust
println!("{}", max(10, 20));      // 20
println!("{}", max(3.14, 2.71));  // 3.14
println!("{}", max('a', 'z'));    // 'z'
```

### 多个 Trait 约束

如果需要多个 Trait：

```rust
fn print_and_compare<T: Printable + PartialOrd>(a: &T, b: &T) {
    a.print();
    b.print();
    if a > b {
        println!("First is greater");
    }
}
```

**使用 `where` 子句（更清晰）：**

```rust
fn print_and_compare<T>(a: &T, b: &T)
where
    T: Printable + PartialOrd,
{
    a.print();
    b.print();
    if a > b {
        println!("First is greater");
    }
}
```

**对 C 开发者的说明：**

- 这类似 C++ 的 concept（C++20）
- 但 Rust 从一开始就有这个机制
- 编译器会在编译时检查所有约束

## 常用的标准 Trait

Rust 标准库提供了很多有用的 Trait，你可以为自己的类型实现它们。

### 1. `Debug` - 调试输出

```rust
#[derive(Debug)]
struct Student {
    id: i32,
    name: String,
    score: i32,
}

let student = Student { id: 1001, name: "Ada".to_string(), score: 92 };
println!("{:?}", student);  // Student { id: 1001, name: "Ada", score: 92 }
```

**`#[derive(Debug)]` 的含义：**

- 自动为类型实现 `Debug` trait
- 不需要手动写实现代码
- 可以用 `{:?}` 格式化输出

### 2. `Clone` - 复制

```rust
#[derive(Clone)]
struct Student {
    id: i32,
    name: String,
    score: i32,
}

let student1 = Student { id: 1001, name: "Ada".to_string(), score: 92 };
let student2 = student1.clone();  // 深拷贝
```

**对 C 开发者的说明：**

- `Clone` 是显式的深拷贝
- 不像 C++ 的拷贝构造函数那样隐式
- 必须显式调用 `.clone()`

### 3. `PartialEq` - 相等比较

```rust
#[derive(PartialEq)]
struct Student {
    id: i32,
    name: String,
    score: i32,
}

let s1 = Student { id: 1001, name: "Ada".to_string(), score: 92 };
let s2 = Student { id: 1001, name: "Ada".to_string(), score: 92 };

if s1 == s2 {
    println!("Same student");
}
```

### 4. `PartialOrd` - 大小比较

```rust
#[derive(PartialOrd, PartialEq)]
struct Student {
    id: i32,
    name: String,
    score: i32,
}

if s1 > s2 {
    println!("s1 is greater");
}
```

**注意：** `PartialOrd` 需要先实现 `PartialEq`

### 组合使用

```rust
#[derive(Debug, Clone, PartialEq)]
struct Student {
    id: i32,
    name: String,
    score: i32,
}
```

一次性实现多个 Trait。

## 手动实现 Trait

有时自动派生不够用，需要手动实现。

### 实现 `Display` - 格式化输出

`Display` trait 不能自动派生，必须手动实现：

```rust
use std::fmt;

impl fmt::Display for Student {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Student(id={}, name={}, score={})",
               self.id, self.name, self.score)
    }
}

// 使用
println!("{}", student);  // Student(id=1001, name=Ada, score=92)
```

**`Display` vs `Debug`：**

- `Debug` 用于调试，格式是 `{:?}`
- `Display` 用于用户友好的输出，格式是 `{}`
- `Debug` 可以自动派生，`Display` 必须手动实现

### 实现 `PartialOrd` - 自定义排序

如果你想自定义比较逻辑：

```rust
use std::cmp::Ordering;

impl PartialOrd for Student {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        // 按分数降序，分数相同按学号升序
        match other.score.cmp(&self.score) {
            Ordering::Equal => Some(self.id.cmp(&other.id)),
            other_order => Some(other_order),
        }
    }
}

impl PartialEq for Student {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
```

**使用：**

```rust
let s1 = Student { id: 1, name: "Alice".to_string(), score: 90 };
let s2 = Student { id: 2, name: "Bob".to_string(), score: 85 };

println!("{}", s1 > s2);  // true（90 > 85）

let mut students = vec![s2, s1];
students.sort_by(|a, b| a.partial_cmp(b).unwrap());
// 现在按分数降序排列
```

## 实战：为 StudentTable 添加泛型能力

### 定义一个通用的 Printable trait

```rust
trait Printable {
    fn print(&self);
}

impl Printable for Student {
    fn print(&self) {
        println!("id={:<4} name={:<12} score={}",
                 self.id, self.name, self.score);
    }
}

impl Printable for StudentSummary {
    fn print(&self) {
        println!("id={:<4} name={:<12} score={} level={}",
                 self.id, self.name, self.score, self.level.name());
    }
}
```

### 通用的打印函数

```rust
fn print_all<T: Printable>(items: &[T]) {
    for item in items {
        item.print();
    }
}

// 使用
print_all(&table.students);
```

这样，任何实现了 `Printable` 的类型都可以用这个函数打印。

## 回到 `main.rs`：这一章对代码的修改

完成这一章后，[`src/main.rs`](../src/main.rs) 有了以下重要改进：

### 1. 定义了 `Printable` trait

```rust
trait Printable {
    fn print(&self);
}
```

统一了打印接口，让不同类型都能用同样的方式打印。

### 2. 为主要类型添加了 `#[derive]` 宏

```rust
#[derive(Debug, Clone)]
struct Student { ... }

#[derive(Debug, Clone)]
struct StudentTable { ... }

#[derive(Debug, Clone)]
struct StudentSummary { ... }

#[derive(Debug, Clone)]
struct TableStats { ... }

#[derive(Debug, Clone)]
enum ScoreLevel { ... }

#[derive(Debug, Clone)]
enum StudentError { ... }
```

**好处：**
- 可以用 `{:?}` 调试输出
- 可以用 `.clone()` 复制对象
- 不需要手动实现这些 trait

### 3. 为 `StudentError` 实现了 `Display` trait

**旧代码：**
```rust
impl StudentError {
    fn message(&self) -> String { ... }
    fn print(&self) {
        println!("{}", self.message());
    }
}
```

**新代码：**
```rust
impl fmt::Display for StudentError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl Printable for StudentError {
    fn print(&self) {
        println!("{}", self);  // 直接用 Display
    }
}
```

**好处：**
- 可以用 `{}` 格式化输出
- 更符合 Rust 的习惯
- 可以用在任何需要 `Display` 的地方

### 4. 为 `Student` 实现了 `PartialEq` 和 `PartialOrd`

**旧代码：**
```rust
impl Student {
    fn compare_by_score(a: &Self, b: &Self) -> Ordering {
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
}
```

**新代码：**
```rust
impl PartialEq for Student {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for Student {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match other.score.cmp(&self.score) {
            Ordering::Equal => Some(self.id.cmp(&other.id)),
            other_order => Some(other_order),
        }
    }
}

impl Student {
    fn compare_by_score(a: &Self, b: &Self) -> Ordering {
        a.partial_cmp(b).unwrap()  // 复用 PartialOrd
    }
}
```

**好处：**
- 可以用 `==` 比较学生是否相等
- 可以用 `>`、`<` 比较学生
- `compare_by_score` 变得更简洁

### 5. 为所有类型实现了 `Printable` trait

```rust
impl Printable for Student { ... }
impl Printable for StudentSummary { ... }
impl Printable for TableStats { ... }
impl Printable for StudentError { ... }
```

**好处：**
- 统一的打印接口
- 可以用泛型函数处理

### 6. 添加了泛型函数 `print_all`

```rust
fn print_all<T: Printable>(items: &[T]) {
    for item in items {
        item.print();
    }
}
```

**使用：**

**旧代码：**
```rust
fn list_all(&self) {
    let students = self.as_slice();
    println!("students: {}", students.len());

    for student in students {
        student.print();
    }
}
```

**新代码：**
```rust
fn list_all(&self) {
    let students = self.as_slice();
    println!("students: {}", students.len());

    print_all(students);  // 使用泛型函数
}
```

**好处：**
- 消除了重复的循环代码
- 任何实现了 `Printable` 的类型都能用
- 代码更简洁

### 7. 在 `run_demo` 中使用泛型函数

**旧代码：**
```rust
let summaries = self.collect_summaries();
for summary in &summaries {
    summary.print();
}
```

**新代码：**
```rust
let summaries = self.collect_summaries();
print_all(&summaries);  // 使用泛型函数
```

### 总结：这一章的改进

| 改进点 | 旧方式 | 新方式 | 好处 |
|--------|--------|--------|------|
| 打印接口 | 每个类型各自实现 | 统一的 `Printable` trait | 接口统一，可用泛型 |
| 调试输出 | 手动实现 | `#[derive(Debug)]` | 自动实现，省代码 |
| 复制对象 | 手动实现 | `#[derive(Clone)]` | 自动实现，省代码 |
| 错误输出 | 自定义 `message()` | `Display` trait | 符合 Rust 习惯 |
| 学生比较 | 手写 `compare_by_score` | `PartialOrd` trait | 可用 `>`、`<` 运算符 |
| 打印循环 | 重复的 `for` 循环 | 泛型函数 `print_all` | 消除重复，更通用 |

**核心思想：**
- 用 trait 定义共同行为
- 用泛型消除重复代码
- 用标准 trait 让类型更"Rust"
- 零成本抽象：运行时没有额外开销

## 对 C 开发者的说明

### 泛型 vs C 的方案

| C 的方案         | 问题         | Rust 的泛型          |
| ---------------- | ------------ | -------------------- |
| 宏 `#define`   | 没有类型检查 | 编译时类型检查       |
| `void*`        | 失去类型安全 | 类型安全             |
| 为每种类型写一遍 | 代码重复     | 写一次，适用多种类型 |
| 函数指针         | 运行时开销   | 编译时单态化，零开销 |

### Trait vs 接口/虚函数

**与 C++ 虚函数的区别：**

- C++：需要继承，虚函数表，运行时开销
- Rust：不需要继承，编译时单态化，零运行时开销

**与 Java 接口的区别：**

- Java：只能在定义类时实现接口
- Rust：可以为已存在的类型实现 Trait（甚至标准库类型）

### 零成本抽象

Rust 的泛型是"零成本抽象"：

```rust
fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// 编译后相当于生成了：
// fn max_i32(a: i32, b: i32) -> i32 { ... }
// fn max_f64(a: f64, b: f64) -> f64 { ... }
```

- 编译时会为每种具体类型生成专门的代码（单态化）
- 运行时没有额外开销
- 类似 C++ 模板，但有更好的类型检查

**这意味着：**

- 抽象不等于性能损失
- 你可以放心使用泛型和 Trait
- 编译后的代码和手写的一样快

## 小结

**泛型的核心：**

- 用 `<T>` 定义类型参数
- 让代码适用于多种类型
- 编译时单态化，零运行时开销

**Trait 的核心：**

- 定义类型的共同行为
- 类似接口，但更灵活
- 可以为已存在的类型实现

**Trait 约束：**

- `T: Trait` 限制泛型类型必须实现某个 Trait
- 让泛型代码能调用 Trait 定义的方法
- 编译器保证类型安全

**常用 Trait：**

- `Debug` - 调试输出 `{:?}`
- `Clone` - 复制
- `PartialEq` - 相等比较 `==`
- `PartialOrd` - 大小比较 `>`
- `Display` - 格式化输出 `{}`

**对 C 开发者：**

- 泛型比宏更安全，比 `void*` 更高效
- Trait 比虚函数更灵活，没有运行时开销
- 零成本抽象：抽象不等于性能损失

## 课后作业

1. 这段代码为什么不能编译？尝试修复它。

```rust
fn print_twice<T>(item: T) {
    println!("{}", item);
    println!("{}", item);
}

fn main() {
    print_twice(42);
}
```

提示：`T` 需要实现什么 Trait？

2. 这段代码为什么不能编译？

```rust
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 5, y: 10 };

    if p1 == p2 {
        println!("Equal");
    }
}
```

提示：`Point` 需要实现什么 Trait？

3. 尝试为这个结构体实现 `Display` trait：

```rust
struct Student {
    id: i32,
    name: String,
}

// 在这里实现 Display

fn main() {
    let student = Student { id: 1001, name: "Ada".to_string() };
    println!("{}", student);  // 应该输出类似 "Student #1001: Ada"
}
```

提示：参考前面 `Display` 的实现示例。
