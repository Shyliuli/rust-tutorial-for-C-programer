# 流程控制与模式匹配：让代码按不同情况走不同分支

前几章里，我们一直在解决“数据怎么表示”“谁拥有这块数据”“接口该借用还是拥有”。

这一章换一个角度，开始看：

**程序到底怎么决定下一步做什么。**

如果你学过 C，那对下面这些词不会陌生：

- `if / else`
- `while`
- `for`

Rust 当然也有这些。除此之外，Rust 还很强调一个很有代表性的工具：

- `match`

再加上一个很常见、但 C 里没有直接对应写法的：

- `loop`

所以这一章我们一起看 5 个东西：

- `if / else`
- `while`
- `for`
- `loop`
- `match`

## `if / else`：最基本的条件分支

这个最好理解。

当你要根据一个条件决定走哪条路时，用的就是 `if / else`：

```rust
if score >= 60 {
    println!("pass");
} else {
    println!("fail");
}
```

和 C 很像，但 Rust 的 `if` 有两个你要顺手记住的点：

1. 条件必须是 `bool`
2. `if` 本身也是表达式，可以有返回值

例如，下面这种写法在 Rust 里是合法的：

```rust
let status = if score >= 60 { "pass" } else { "fail" };
```

在当前 `main.rs` 里，`if / else` 最直接的落点依然很多，比如新增、更新、删除学生时的失败判断。

例如 [`src/main.rs`](../src/main.rs) 里会先判断学号是否已经存在，再决定是否继续新增。

## `while`：条件成立时继续循环

如果你已经知道“循环什么时候结束”，而且循环过程天然就是“检查条件，然后继续”，那 `while` 很顺手。

例如：

```rust
let mut i = 0;

while i < 3 {
    println!("{}", i);
    i += 1;
}
```

这一章里，我们没有把 `while` 完全淘汰掉，因为它在“手动控制下标”时仍然很好理解。

比如当前 [`src/main.rs`](../src/main.rs) 里的：

```rust
fn table_find_index_by_id(t: &StudentTable, id: i32) -> isize
```

就还是 `while + 下标` 的写法。

这是很自然的，因为这个函数想表达的就是：

1. 从第 0 个学生开始
2. 一直往后看
3. 找到就返回
4. 找不到就结束

对于这种“按下标一点点推进”的逻辑，`while` 很直接。

## `for`：遍历集合时最自然

和 `while` 相比，`for` 更适合“把一批东西一个个拿出来处理”。

例如：

```rust
for student in students {
    print_student(student);
}
```

这比手动维护：

- `i`
- `i < len`
- `i += 1`

要更紧凑，也更不容易写错。

所以这一章里，我们把几个典型的“遍历整批数据”场景改成了 `for`：

- `table_list_all`
- `table_collect_summaries`
- `print_student_summaries`

这几个函数都有同一个特点：

**重点是“对每个元素做什么”，而不是“下标怎么加一”。**

这时候 `for` 就是更合适的写法。

另外，`for` 不只是能遍历切片、`Vec` 这种集合，它还经常和范围一起用：

```rust
for i in 0..10 {
    println!("{}", i);
}
```

这会打印 `0` 到 `9`，不会打印 `10`。

如果你前一章已经熟悉过切片里的 `a..b`，这里其实是同一套直觉：

- `0..10` 是左闭右开
- 起点 `0` 包含在内
- 终点 `10` 不包含在内

对 C 程序员来说，你几乎可以把它先粗略理解成：

```c
for (int i = 0; i < 10; i++) {
    printf("%d\n", i);
}
```

只是 Rust 把“起点到终点这一段”先写成了一个范围，再交给 `for` 去遍历。

## `loop`：就是无限循环，但可以主动 `break`

`loop` 的意思很直接：

```rust
loop {
    println!("run");
}
```

它会一直循环下去，直到你手动 `break`。

所以它适合那种：

- 一开始并不知道循环会跑多少次
- 什么时候结束，要靠循环内部的判断来决定

这一章里，我们新增了：

```rust
fn table_next_available_id(t: &StudentTable, start: i32) -> i32
```

它的实现思路就是：

1. 先从 `start` 开始试
2. 如果这个学号已经被占用，就继续试下一个
3. 一直试到找到没被占用的学号为止

这种逻辑用 `loop` 很自然：

```rust
loop {
    if table_find_index_by_id(t, id) < 0 {
        break id;
    }
    id += 1;
}
```

这里还有一个 Rust 很值得记住的小点：

**`break` 可以直接带一个返回值。**

也就是说，这个 `loop` 不是“傻转圈”，而是在某个时刻把结果直接 `break` 出去。

这和 C 里常见的“先定义结果变量，再在循环里赋值，最后再 return”相比，往往更紧凑一些。

## `match`：Rust 版“按模式分情况处理”

如果你学过 C，可以先把 `match` 粗略联想到 `switch`。

但 Rust 的 `match` 比 `switch` 强很多。

它不是只会比对整数常量，而是会做更一般的“模式匹配”。

先看一个简单例子：

```rust
match level {
    ScoreLevel::Excellent => "excellent",
    ScoreLevel::Pass => "pass",
    ScoreLevel::Fail => "fail",
}
```

这比“用几个整数表示状态，再手动约定含义”清楚得多。

当前 [`src/main.rs`](../src/main.rs) 里，`match` 有两个很自然的落点。

第一个是：

```rust
fn score_level_name(level: &ScoreLevel) -> &'static str
```

这里根据枚举值返回不同文字。

第二个是统计人数时：

```rust
match score_level(student.score) {
    ScoreLevel::Excellent => excellent += 1,
    ScoreLevel::Pass => pass += 1,
    ScoreLevel::Fail => fail += 1,
}
```

这说明 `match` 最适合的场景之一就是：

**“这个值只有几种可能，而且我希望每种都写清楚。”**

另外，这一章里 `score_level` 本身也改成了 `match`：

```rust
fn score_level(score: i32) -> ScoreLevel {
    match score {
        s if s >= 85 => ScoreLevel::Excellent,
        s if s >= 60 => ScoreLevel::Pass,
        _ => ScoreLevel::Fail,
    }
}
```

这里的 `_` 可以理解成“其他所有情况”。

## 回到 `main.rs`：这一章具体改了什么

这一章没有改数据结构的核心表示，而是改“代码怎么走”。

主要变化有这些：

1. `table_list_all`、`table_collect_summaries`、`print_student_summaries` 改成了 `for`
2. `table_find_index_by_id` 和 `table_stats_tuple` 继续保留 `while`
3. 新增 `table_next_available_id`，用 `loop` 查找下一个空闲学号
4. `score_level` 和等级统计用 `match`

这几处改动合在一起，正好能看出它们各自的分工：

- `if / else`：做基本条件判断
- `while`：适合手动推进条件循环
- `for`：适合遍历集合
- `loop`：适合“先循环，什么时候停由内部决定”
- `match`：适合把几种情况写全

## 小结

- Rust 有你熟悉的 `if / else`、`while`、`for`
- Rust 还很强调 `match`
- `loop` 是一个更底层、更通用的循环工具
- 同样是“循环”，`while`、`for`、`loop` 的使用场景并不一样
- 同样是“分支”，`if / else`、`match` 的表达重点也不一样
- 这一章在 [`src/main.rs`](../src/main.rs) 里的重点，不是新增复杂功能，而是让现有逻辑开始用更合适的控制流表达

## 课后作业


1. 这段代码为什么不能通过编译？把它修好。

```rust
fn main() {
    let score = 75;

    if score {
        println!("pass");
    } else {
        println!("fail");
    }
}
```

2. 这段 `while` 为什么会出问题？把它修好。

```rust
fn main() {
    let mut i = 0;

    while i < 5 {
        println!("{}", i);
    }
}
```

3. 先运行下面的代码，观察它实际打印了什么。然后把它改成打印 `0` 到 `9`。

```rust
fn main() {
    for i in 0..=10 {
        println!("{}", i);
    }
}
```

4. 这段 `loop` 为什么停不下来？把它改成“找到第一个大于 100 且能被 7 整除的整数，然后打印并退出”。

```rust
fn main() {
    let mut x = 100;

    loop {
        x += 1;
        if x % 7 == 0 {
            println!("{}", x);
        }
    }
}
```

5. 这段 `match` 为什么不能通过编译？把它修好。

```rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn main() {
    let light = Light::Yellow;

    match light {
        Light::Red => println!("stop"),
        Light::Green => println!("go"),
    }
}
```
