# `struct` 与 `impl`：面向对象的手法

## 从 C 风格到面向对象

前面几章已经把数据类型和错误处理改成了 Rust 风格，但代码组织还是 C 风格：

**C 风格的问题：**

- 数据只是”装数据”：`struct Student { ... }`
- impl 块让你可以为类型定义方法：行为分散在自由函数里：`table_add_student(&mut t, ...)`
- 数据和行为分离，不知道类型能做什么

**本章目标：**
把数据和行为组合起来，这就是面向对象的核心思想。

Rust 的实现方式：

- **`struct`** - 定义数据结构
- **`impl`** - 为类型添加方法

## `struct`：定义数据结构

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

这部分和 C 的 `struct` 类似，只是定义数据布局。

### 用结构体替代元组

**不好的做法（元组）：**

```rust
fn table_stats(t: &StudentTable) -> (usize, f64, i32, i32)
// 返回什么？需要记忆每个位置的含义
```

**更好的做法（结构体）：**

```rust
struct TableStats {
    count: usize,
    average: f64,
    best: i32,
    worst: i32,
}

fn table_stats(t: &StudentTable) -> TableStats
// 字段有名字，含义清晰
```

## `impl`：为类型添加方法

`impl` 块让你可以为类型定义方法，这是 Rust 实现面向对象的核心机制。

```rust
impl Student {
    // 关联函数（没有 self，类似构造函数）
    fn new(id: i32, name: &str, score: i32) -> Result<Self, StudentError> {
        // 验证输入
        if name.is_empty() {
            return Err(StudentError::EmptyName);
        }
        if !(0..=100).contains(&score) {
            return Err(StudentError::InvalidScore(score));
        }
        Ok(Self {
            id,
            name: name.to_string(),
            score,
        })
    }

    // 只读方法（&self）
    fn print(&self) {
        println!(“id: {}, name: {}, score: {}”, self.id, self.name, self.score);
    }

    // 可变方法（&mut self）
    fn update(&mut self, new_name: &str, new_score: i32) -> Result<(), StudentError> {
        // 验证并更新
        if new_name.is_empty() {
            return Err(StudentError::EmptyName);
        }
        if !(0..=100).contains(&new_score) {
            return Err(StudentError::InvalidScore(new_score));
        }
        self.name = new_name.to_string();
        self.score = new_score;
        Ok(())
    }
}
```

### 三种接收者：详解

Rust 的方法可以用三种不同的方式接收 `self`，这直接对应了所有权系统的三种情况。

#### 1. `&self` - 只读借用（最常用）

```rust
impl Student {
    fn print(&self) {
        println!("id: {}, name: {}, score: {}", self.id, self.name, self.score);
    }

    fn level(&self) -> ScoreLevel {
        if self.score >= 90 {
            ScoreLevel::Excellent
        } else if self.score >= 60 {
            ScoreLevel::Pass
        } else {
            ScoreLevel::Fail
        }
    }
}

// 使用
let student = Student::new(1001, "Ada", 92)?;
student.print();        // 只读，不消耗 student
student.print();        // 可以多次调用
let level = student.level();  // 仍然可用
```

**对应 C 语言：**

```c
void student_print(const Student* self) {
    printf("id: %d, name: %s, score: %d\n", self->id, self->name, self->score);
}
```

**使用场景：**

- 只需要读取数据，不修改
- 可以同时有多个只读借用
- 最常见的方法类型

#### 2. `&mut self` - 可变借用

```rust
impl Student {
    fn update(&mut self, new_name: &str, new_score: i32) -> Result<(), StudentError> {
        if new_name.is_empty() {
            return Err(StudentError::EmptyName);
        }
        if !(0..=100).contains(&new_score) {
            return Err(StudentError::InvalidScore(new_score));
        }
        self.name = new_name.to_string();  // 修改字段
        self.score = new_score;            // 修改字段
        Ok(())
    }

    fn add_bonus(&mut self, bonus: i32) {
        self.score = (self.score + bonus).min(100);
    }
}

// 使用
let mut student = Student::new(1001, "Ada", 92)?;
student.update("Ada Lovelace", 95)?;  // 需要 mut
student.add_bonus(5);                  // 修改分数
```

**对应 C 语言：**

```c
void student_update(Student* self, const char* new_name, int new_score) {
    strcpy(self->name, new_name);
    self->score = new_score;
}
```

**使用场景：**

- 需要修改对象的字段
- 同一时间只能有一个可变借用
- 调用时对象必须声明为 `mut`

**重要限制：**

```rust
let mut student = Student::new(1001, "Ada", 92)?;
student.update("Ada", 95)?;  // 可变借用
student.print();             // 可变借用结束后，可以再次借用
```

#### 3. `self` - 获取所有权（较少用）

```rust
impl Student {
    // 消耗对象，转换成另一种类型
    fn into_summary(self) -> StudentSummary {
        StudentSummary {
            id: self.id,
            name: self.name,
            score: self.score,
            level: self.level(),
        }
    }

    // 消耗对象，提取内部数据
    fn into_name(self) -> String {
        self.name  // 移出 name，student 被消耗
    }
}

// 使用
let student = Student::new(1001, "Ada", 92)?;
let summary = student.into_summary();  // student 被消耗
// student.print();  // 编译错误！student 已经不存在了
```

**对应 C 语言：**

```c
// C 语言没有直接对应，类似于：
StudentSummary student_into_summary(Student self) {
    // 注意：这里是值传递，会复制整个结构体
    // Rust 的 self 是移动，不复制
    StudentSummary summary = { ... };
    return summary;
}
```

**使用场景：**

- 类型转换（`into_xxx` 系列方法）
- 消耗对象以提取内部资源
- 构建器模式（builder pattern）
- 调用后对象不可再用

**为什么较少用：**

- 调用后对象被消耗，不能再使用
- 大多数情况下借用就够了
- 主要用于明确需要"转移所有权"的场景

### 三种接收者对比表

| 接收者        | 能否修改 | 调用后对象 | C 语言类比         | 典型用途           |
| ------------- | -------- | ---------- | ------------------ | ------------------ |
| `&self`     | 否       | 仍可用     | `const T*`       | 读取、查询、打印   |
| `&mut self` | 是       | 仍可用     | `T*`             | 修改字段、更新状态 |
| `self`      | 是       | 被消耗     | 值传递（但不复制） | 类型转换、提取资源 |

### 对 C 开发者的说明

**关键区别：**

1. **编译期检查**：Rust 在编译时就检查借用规则，C 需要程序员自己保证
2. **不能同时存在**：不能同时有可变借用和其他借用（编译器强制）
3. **移动语义**：`self` 是移动不是复制，比 C 的值传递更高效

**常见模式：**

```rust
impl Student {
    // 查询方法：&self
    fn get_score(&self) -> i32 { self.score }

    // 修改方法：&mut self
    fn set_score(&mut self, score: i32) { self.score = score; }

    // 转换方法：self
    fn into_string(self) -> String { format!("{}", self.name) }
}
```

**编译器会帮你：**

- 防止在可变借用期间读取
- 防止在借用期间移动对象
- 防止使用已被消耗的对象

## 从自由函数到方法：对比

### C 风格（函数在外面）

```rust
// 定义
fn table_add_student(t: &mut StudentTable, id: i32, name: &str, score: i32)
    -> Result<(), StudentError> { ... }

fn table_update_student(t: &mut StudentTable, id: i32, name: &str, score: i32)
    -> Result<(), StudentError> { ... }

fn table_delete_student(t: &mut StudentTable, id: i32)
    -> Result<(), StudentError> { ... }

// 调用
table_add_student(&mut table, 1005, “Eric”, 88)?;
table_update_student(&mut table, 1002, “Bobby”, 95)?;
table_delete_student(&mut table, 1003)?;
```

**C 开发者会很熟悉这种风格：**

- 第一个参数总是”被操作的对象”
- 函数名用前缀（`table_`）来分组
- 这就是 C 语言中模拟面向对象的常见做法

### 面向对象风格（方法在类型上）

```rust
// 定义
impl StudentTable {
    fn add_student(&mut self, id: i32, name: &str, score: i32)
        -> Result<(), StudentError> { ... }

    fn update_student(&mut self, id: i32, name: &str, score: i32)
        -> Result<(), StudentError> { ... }

    fn delete_student(&mut self, id: i32)
        -> Result<(), StudentError> { ... }
}

// 调用
table.add_student(1005, “Eric”, 88)?;
table.update_student(1002, “Bobby”, 95)?;
table.delete_student(1003)?;
```

**改进：**

- 代码更接近自然语言：”表.添加学生”
- 类型的能力一目了然（看 `impl` 块就知道）
- 不需要记忆函数名前缀（`table_`）
- 编译器能更好地检查类型和借用规则

## 代码组织：按类型划分职责

在 C 语言中，你可能会把所有学生相关的函数放在一起，用命名前缀来区分：

```c
student_create()
student_update()
student_print()
table_add_student()
table_find_student()
table_sort()
```

Rust 的 `impl` 让这种组织更清晰：

### `Student` - 单个学生的行为

```rust
impl Student {
    fn new(id: i32, name: &str, score: i32) -> Result<Self, StudentError>
    fn update(&mut self, name: &str, score: i32) -> Result<(), StudentError>
    fn level(&self) -> ScoreLevel
    fn summary(&self) -> StudentSummary
    fn print(&self)
}
```

**职责：** 单个学生对象自己的验证、修改、展示

### `StudentTable` - 学生集合的行为

```rust
impl StudentTable {
    fn new() -> Self
    fn add_student(&mut self, id: i32, name: &str, score: i32) -> Result<(), StudentError>
    fn update_student(&mut self, id: i32, name: &str, score: i32) -> Result<(), StudentError>
    fn delete_student(&mut self, id: i32) -> Result<(), StudentError>
    fn find_student(&self, id: i32) -> Option<&Student>
    fn sort_by_score(&mut self)
    fn stats(&self) -> Option<TableStats>
}
```

**职责：** 管理学生集合，提供查找、增删改、排序、统计等功能

### 为什么这样组织更好？

**对比 C 风格：**

- C：所有函数平铺，靠命名前缀分组，容易混乱
- Rust：按类型组织，看 `impl` 块就知道类型能做什么

**工程价值：**

- 新人看代码时，直接看类型定义就能了解能力边界
- 修改功能时，知道去哪个 `impl` 块找
- 类型自己负责维护自己的约束（如 `Student::new` 验证输入）

## 小结

**面向对象的核心：**

- `struct` 定义数据
- `impl` 定义行为
- 数据和行为组合在一起

**从 C 到 Rust 的转变：**

| C 风格                     | Rust 面向对象风格          |
| -------------------------- | -------------------------- |
| `struct` 只装数据        | `struct` + `impl` 组合 |
| 函数在外面，用前缀分组     | 方法在类型上，自然分组     |
| `table_add(&mut t, ...)` | `t.add(...)`             |
| 手动维护约定               | 类型系统强制检查           |

**Rust 的面向对象特点：**

- 不需要复杂的继承体系
- 用 `impl` 把方法附加到类型上
- 用 `&self` / `&mut self` 明确表达读写权限
- 用结构体替代元组，让代码更清晰
- 让类型自己负责维护自己的不变量（如 `Student::new` 验证输入）

**对 C 开发者的建议：**

- 把”第一个参数是被操作对象”的函数改成方法
- 把验证逻辑放在类型的构造函数里（`new`）
- 用 `&self` 表示只读，`&mut self` 表示可修改
- 这样编译器能帮你检查很多运行时才会出现的错误

## 课后作业

### 练习 ：从 C 风格改写成方法

**C 风格代码：**

```rust
struct Book {
    title: String,
    author: String,
    pages: u32,
}

fn book_new(title: &str, author: &str, pages: u32) -> Book {
    Book {
        title: title.to_string(),
        author: author.to_string(),
        pages,
    }
}

fn book_print(book: &Book) {
    println!("{} by {}, {} pages", book.title, book.author, book.pages);
}

fn book_is_long(book: &Book) -> bool {
    book.pages > 300
}

fn main() {
    let book = book_new("Rust Book", "Steve", 500);
    book_print(&book);
    println!("Is long: {}", book_is_long(&book));
}
```

**任务：**

- 将所有自由函数改写成 `Book` 的方法
- 使用 `impl Book { ... }` 块
- 修改 `main` 函数中的调用方式
