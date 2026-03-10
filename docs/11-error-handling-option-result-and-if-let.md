# 错误处理：带值的枚举、`Option`、`Result` 与 `if let`

## 为什么需要更好的错误处理

前面几章里，我们已经把示例程序改得越来越像 Rust：

- 底层动态数组 → `Vec`
- 字符串 → `String`
- 控制流 → 更自然的 Rust 风格

但有一个地方依然很像 C：**失败时，到底怎么表示？**

### C 风格的问题

目前代码中的错误处理方式：

- 找不到时返回 `-1`
- 成功返回 `true`，失败返回 `false`
- 用 `println!` 打印错误信息

**这些方式的问题：**

- `-1` 的含义需要记忆，不够明确
- `false` 只表示”失败了”，不说明原因
- 错误信息只是打印，类型系统无法追踪

### Rust 的解决方案

本章将把”靠约定”的失败表示，换成 Rust 的标准方式：

- **`Option<T>`** - 表示”有值或无值”
- **`Result<T, E>`** - 表示”成功或失败，并携带详细信息”
- **带数据的枚举** - 让错误类型化
- **`if let`** - 简化模式匹配

## 带值枚举：让错误类型化

### 从简单枚举到带值枚举

上一章的简单枚举：

```rust
enum ScoreLevel {
    Excellent,  // 只是一个标签
    Pass,
    Fail,
}
```

**本章的关键进步：枚举分支可以携带数据**

### 实例：`StudentError` 枚举

在 [`src/main.rs`](../src/main.rs) 中定义：

```rust
enum StudentError {
    DuplicateId(i32),    // 携带冲突的学号
    NotFound(i32),       // 携带未找到的学号
    InvalidScore(i32),   // 携带非法的分数
    EmptyName,           // 不携带额外数据
}
```

**两种分支类型：**

- **无数据分支**：`EmptyName` - 仅表示一种状态
- **有数据分支**：`DuplicateId(i32)` - 携带相关信息

### 为什么这样更好？

**传统方式：**

```rust
return false;  // 失败了，但不知道为什么
println!(“Error: duplicate id”);  // 信息只能打印，无法传递
```

**Rust 方式：**

```rust
return Err(StudentError::DuplicateId(1002));  // 类型化的错误 + 具体数据
```

**优势：**

- ✓ 错误类型明确（是重复ID，不是其他错误）
- ✓ 错误数据完整（具体是哪个ID：1002）
- ✓ 类型系统可追踪（编译器强制处理）

## `Option<T>`：优雅地表示”可能没有值”

### 核心概念

`Option<T>` 的定义：

```rust
enum Option<T> {
    Some(T),  // 有值
    None,     // 无值
}
```

**与 C 的对比：**

- C：用 `-1`、`NULL`、特殊值表示”没有”
- Rust：用类型系统明确表达”可能没有值”

### 实战：查找函数的改进

**旧版本（C 风格）：**

```rust
fn table_find_index_by_id(t: &StudentTable, id: i32) -> isize {
    // 找到返回下标，找不到返回 -1
    // 问题：-1 不是合法的下标，需要特殊处理
}
```

**新版本（Rust 风格）：**

```rust
fn table_find_index_by_id(t: &StudentTable, id: i32) -> Option<usize> {
    // 找到返回 Some(idx)
    // 找不到返回 None
}
```

**改进点：**

- ✓ 返回类型是 `usize`（真正的下标类型）
- ✓ 不需要用 `-1` 这种”魔法值”
- ✓ 编译器强制检查是否处理了 `None` 的情况

### 更进一步：直接返回引用

```rust
fn table_find_student(t: &StudentTable, id: i32) -> Option<&Student> {
    // Some(&Student) - 找到了，返回共享借用
    // None           - 没找到
}
```

**为什么这样更好？**

很多时候你真正需要的不是”下标是多少”，而是”学生对象在哪里”。`Option<&Student>` 直接表达了这个意图。

## `Result<T, E>`：明确的成功与失败

### 核心概念

`Result<T, E>` 的定义：

```rust
enum Result<T, E> {
    Ok(T),   // 成功，携带结果
    Err(E),  // 失败，携带错误信息
}
```

**与 `Option` 的区别：**

- `Option<T>`：关注”有没有值”
- `Result<T, E>`：关注”成功还是失败，失败原因是什么”

### 实战：从 `bool` 到 `Result`

**旧版本（信息不足）：**

```rust
fn table_add_student(...) -> bool {
    // true  - 成功
    // false - 失败（但不知道为什么失败）
}
```

**可能的失败原因：**

- 学号重复？
- 学号不存在？
- 分数非法？
- 名字为空？

`bool` 无法区分这些情况！

**新版本（信息完整）：**

```rust
fn table_add_student(...) -> Result<(), StudentError> {
    // Ok(())                          - 成功
    // Err(StudentError::DuplicateId)  - 失败：学号重复
    // Err(StudentError::InvalidScore) - 失败：分数非法
    // ...
}
```

### `()` 是什么？

`Result<(), StudentError>` 中的 `()` 表示：

- **成功了，但没有额外的返回值**
- 类似于 C 中的 `void`，但在类型系统中是一个真实的类型

### 实际使用示例

```rust
// 检查学号是否重复
if table_find_index_by_id(t, id).is_some() {
    return Err(StudentError::DuplicateId(id));  // 明确的错误类型 + 数据
}

// 检查分数是否合法
if !(0..=100).contains(&score) {
    return Err(StudentError::InvalidScore(score));  // 携带非法的分数值
}
```

**对比旧方式：**

```rust
// 旧：return false;  // 失败了，但调用者不知道原因
// 新：return Err(StudentError::DuplicateId(id));  // 清晰明确
```

## 模式匹配：提取枚举中的数据

### 错误消息转换函数

有了 `StudentError` 后，可以写一个函数将错误转换为可读消息：

```rust
fn student_error_message(err: &StudentError) -> String {
    match err {
        StudentError::DuplicateId(id) =>
            format!(“add failed: id already exists: {}”, id),
        StudentError::NotFound(id) =>
            format!(“id not found: {}”, id),
        StudentError::InvalidScore(score) =>
            format!(“invalid score: {}, score must be in 0..=100”, score),
        StudentError::EmptyName =>
            “name cannot be empty”.to_string(),
    }
}
```

### 关键特性：数据绑定

**`match` 不仅能分支，还能提取数据：**

```rust
StudentError::DuplicateId(id)    // 把枚举中的 id 绑定到变量
StudentError::InvalidScore(score) // 把枚举中的 score 绑定到变量
```

**这就是带值枚举的威力：**

- 错误的**类型**（是哪种错误）
- 错误的**数据**（具体的值）
- 统一在一个类型中表达

## `if let`：轻量级的模式匹配

### 什么时候用 `if let`？

当你**只关心某一种匹配情况**时，`if let` 比完整的 `match` 更简洁。

### 示例 1：处理 `Option`

**使用 `if let`：**

```rust
fn table_find_and_print(t: &StudentTable, id: i32) -> Result<(), StudentError> {
    if let Some(student) = table_find_student(t, id) {
        print_student(student);  // 找到了就打印
        Ok(())
    } else {
        Err(StudentError::NotFound(id))  // 没找到就返回错误
    }
}
```

**等价的 `match` 写法：**

```rust
match table_find_student(t, id) {
    Some(student) => {
        print_student(student);
        Ok(())
    }
    None => Err(StudentError::NotFound(id)),
}
```

### 示例 2：处理 `Result`

**只关心错误情况：**

```rust
if let Err(err) = table_add_student(t, 1006, “”, 120) {
    print_student_error(&err);  // 只在失败时打印错误
}
```

**含义：**

- 如果操作失败（返回 `Err`）
- 就提取错误并打印
- 成功的情况不处理

### 何时选择 `if let` vs `match`？

| 场景                 | 推荐       |
| -------------------- | ---------- |
| 只关心一种情况       | `if let` |
| 需要处理所有分支     | `match`  |
| 需要编译器检查完整性 | `match`  |

## `?` 操作符：简化错误传播

### 什么是 `?`？

在 `seed_sample` 和 `run_demo` 中，你会看到：

```rust
table_add_student(t, 1001, "Ada", 92)?;
```

**`?` 的作用：**

- 如果成功（`Ok`）→ 继续执行
- 如果失败（`Err`）→ 立即返回错误给调用者

### 展开理解

**使用 `?`：**

```rust
table_add_student(t, 1001, "Ada", 92)?;
```

**等价于：**

```rust
match table_add_student(t, 1001, "Ada", 92) {
    Ok(()) => {},                    // 成功，继续
    Err(err) => return Err(err),     // 失败，立即返回
}
```

### 为什么有用？

**不用 `?` 的代码：**

```rust
fn seed_sample(t: &mut StudentTable) -> Result<(), StudentError> {
    match table_add_student(t, 1001, "Ada", 92) {
        Ok(()) => {},
        Err(err) => return Err(err),
    }
    match table_add_student(t, 1002, "Bob", 85) {
        Ok(()) => {},
        Err(err) => return Err(err),
    }
    // ... 重复的模板代码
}
```

**使用 `?` 的代码：**

```rust
fn seed_sample(t: &mut StudentTable) -> Result<(), StudentError> {
    table_add_student(t, 1001, "Ada", 92)?;
    table_add_student(t, 1002, "Bob", 85)?;
    // 简洁清晰
    Ok(())
}
```

**关键点：**

- `?` 不是新类型，是语法糖
- 只能在返回 `Result` 或 `Option` 的函数中使用
- 现在记住用法即可，细节后续深入

## 本章改动总结

### 核心变化

**1. 查找函数：从特殊值到 `Option`**

```rust
// 旧：fn table_find_index_by_id(...) -> isize  // 返回 -1 表示未找到
// 新：fn table_find_index_by_id(...) -> Option<usize>
// 新：fn table_find_student(...) -> Option<&Student>
```

**2. 修改函数：从 `bool` 到 `Result`**

```rust
// 旧：fn table_add_student(...) -> bool
// 新：fn table_add_student(...) -> Result<(), StudentError>
// 同样适用于 update 和 delete
```

**3. 错误类型化**

```rust
enum StudentError {
    DuplicateId(i32),
    NotFound(i32),
    InvalidScore(i32),
    EmptyName,
}
```

**4. 简化的模式匹配**

```rust
// 使用 if let 处理单一情况
if let Some(student) = table_find_student(t, id) {
    print_student(student);
}

// 使用 ? 简化错误传播
table_add_student(t, 1001, “Ada”, 92)?;
```

### 设计理念

Rust 的错误处理不是”另外发明一套机制”，而是：

- **用枚举表达状态**（成功/失败/缺失）
- **用模式匹配处理分支**
- **让类型系统追踪错误**

这样编译器就能帮你检查：

- ✓ 是否处理了所有错误情况
- ✓ 是否正确提取了数据
- ✓ 是否遗漏了 `None` 的处理

## 小结

| 概念                       | 作用               | 示例                      |
| -------------------------- | ------------------ | ------------------------- |
| **带值枚举**         | 分支可携带数据     | `DuplicateId(i32)`      |
| **`Option<T>`**    | 表示”有值或无值” | `Some(5)` / `None`    |
| **`Result<T, E>`** | 表示”成功或失败” | `Ok(())` / `Err(...)` |
| **`if let`**       | 轻量级模式匹配     | `if let Some(x) = ...`  |
| **`?`**            | 简化错误传播       | `func()?;`              |

**本章核心改进：**

- 从 `-1`、`bool` 等约定式失败表示
- 转向 `Option` / `Result` 的类型化错误处理
- 让编译器帮你检查错误处理的完整性

## 课后作业


1. 这段代码为什么不能通过编译？把它修好

```rust
fn main() {
    let x: Option<i32> = Some(5);
    println!("{}", x + 1);
}
```

2. 这段代码为什么不能通过编译？把它修好

```rust
fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("divide by zero")
    } else {
        Ok(a / b)
    }
}

fn main() {
    let x = divide(10, 0);
    println!("{}", x);
}
```

3. 这段 `match` 为什么不完整？把它修好。

```rust
fn main() {
    let name = Some("Ada");

    match name {
        Some(x) => println!("{}", x),
    }
}
```

4. 这段 `if let` 为什么什么都没打印？把它改成能正确打印错误。

```rust
fn main() {
    let result: Result<i32, &str> = Err("bad input");

    if let Ok(x) = result {
        println!("{}", x);
    }
}
```
