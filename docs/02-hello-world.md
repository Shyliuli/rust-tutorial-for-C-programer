# 运行 Hello World

环境已经配好，接下来终于可以做一件每门语言都逃不过的事情：

写一个 `Hello World`。

别小看这一步。它虽然简单，却非常重要，因为它会同时帮你确认三件事：

- 项目能不能正常创建
- 代码能不能正常编译
- 运行结果能不能正确输出

如果这一关顺利通过，后面很多事情都会轻松不少。

## 创建项目

先用 Cargo 创建一个新项目：

```bash
cargo new hello_rust
cd hello_rust
```

执行完后，你会得到一个标准的 Rust 项目目录：

```text
hello_rust/
├── Cargo.toml
└── src/
    └── main.rs
```

这里先只记住两样东西：

- `Cargo.toml`：项目配置文件
- `src/main.rs`：程序入口

别的先不用管，后面自然会慢慢见到。

## 第一段 Rust 代码

打开 `src/main.rs`，你通常会看到 Cargo 已经帮你生成了一份默认代码：

```rust
fn main() {
    println!("Hello, world!");
}
```

这就是 Rust 版的 Hello World。

哪怕你现在还不完全懂，也可以先粗略地这样理解：

- `fn main()` 表示程序入口
- `println!` 表示把一行文本打印到终端
- `"Hello, world!"` 就是要打印的内容

这里有一个细节值得你先留个印象：`println!` 后面带了一个 `!`。

它不是写错了，也不是表示“打印得更用力一点”，而是说明 `println!` 是一个宏。至于宏到底是什么，现在完全不用深究，先把它当成“Rust 提供的特殊调用形式”即可。

## 运行程序

在项目目录下执行：

```bash
cargo run
```

如果一切正常，你会看到类似输出：

```text
Hello, world!
```

这说明你的第一个 Rust 程序已经成功运行。

到这里为止，你其实已经完成了一次非常完整的开发闭环：

1. 创建项目
2. 编写代码
3. 编译程序
4. 运行并看到结果

对于入门来说，这比多记几个语法点更重要。

## 顺手认识一下 Cargo

在 Hello World 这一步，你只需要先认识 Cargo 的两个作用：

- 它是构建工具
- 它是包管理器

当前最常用的几个命令如下：

```bash
cargo new hello_rust
cargo build
cargo run
cargo check
```

你可以先这样理解：

- `cargo new`：创建新项目
- `cargo build`：编译项目
- `cargo run`：编译并运行
- `cargo check`：只检查代码，不生成最终可执行文件，通常更快

其中 `cargo run` 是入门阶段最常用的命令，因为它最省脑子。

## 不要在这一章塞太多东西

很多教程写到 Hello World，就忍不住把函数、变量、类型、控制流、所有权全塞进来。

我们不这么做。

这一章的任务非常单纯：

- 知道 Rust 项目长什么样
- 知道入口函数是 `main`
- 知道如何打印一行内容
- 知道如何用 `cargo run` 把程序跑起来

只要这几点已经建立，Hello World 这一章就完成使命了。

## 试着自己改一改

现在你可以做一个非常小的练习：把输出改成你自己的内容，例如：

```rust
fn main() {
    println!("你好，Rust！");
}
```

然后再次执行：

```bash
cargo run
```


## 小结

这一章其实只做了一件事：让 Rust 真正开口说了第一句话。

你现在已经知道：

- 如何用 Cargo 创建项目
- Rust 程序入口是 `fn main()`
- 如何使用 `println!` 输出内容
- 如何通过 `cargo run` 运行程序

从下一章开始，我们会把注意力从“先跑起来”逐渐转向“这门语言到底是怎么工作的”。
