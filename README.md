# Rust 101：从入门到实际项目

欢迎来学习 Rust！不用一次看懂所有权，也不必先学完所有语法才动手。每次挑一个小目标，运行代码、改一改、观察编译器和测试的反馈；卡住时休息一下再回来。

## 开始之前

安装 [Rust 和 Cargo](https://www.rust-lang.org/tools/install)，更新稳定版工具链并检查版本：

```bash
rustup update stable
rustc --version
cargo --version
```

课程使用 **Rust 2024 edition**（语言版本至少需要 Rust 1.85）；请使用最新稳定版，锁定的第三方依赖可能要求更高版本。生态课程的依赖由 `Cargo.lock` 固定，首次构建需要访问 crates.io。推荐安装带 rust-analyzer 的编辑器，但不是必需的。

每个 `lessons/` 下的目录都是独立的 Cargo 项目：不需要构建其他课程，也没有共享工作区。在仓库根目录可以通过 `--manifest-path` 直接运行或测试任意课程：

```bash
cargo run --manifest-path lessons/01-basics/Cargo.toml
cargo test --manifest-path lessons/01-basics/Cargo.toml
```

也可以先 `cd lessons/01-basics`，再运行 `cargo run`、`cargo test`。运行单个测试可用 `cargo test 测试名`。修改后用 `cargo fmt --check` 和 `cargo clippy --all-targets` 检查（必要时通过 `rustup component add rustfmt clippy` 安装）。

## 学习路线

推荐按顺序学习，但每个项目都能单独运行。以下只有前三课已经实现；后续是路线图，不是现成课程。

| 阶段 | 主题与实践 | 状态 |
| --- | --- | --- |
| 1 | 变量、类型、函数、分支和测试：成绩分类 | 已实现 |
| 2 | 所有权、借用、集合和 `Option`：统计单词 | 已实现 |
| 3 | 异步与 Web 入门：Tokio、Axum、Serde 和 HTTP 测试 | 已实现 |
| 4 | 结构体、枚举、模式匹配、`Result`、错误传播；实现命令行工具（clap） | 计划 |
| 5 | trait、泛型、生命周期、迭代器、模块和文档测试；重构工具为库 | 计划 |
| 6 | 智能指针、并发、async/await、任务取消；用 Tokio 实现并发任务 | 计划 |
| 7 | 数据库与持久化（SQLx）、配置、日志与追踪（tracing）；扩展 Web 服务 | 计划 |
| 8 | 性能分析、unsafe 边界、安全、部署与维护；完成有测试的综合项目 | 计划 |

第三课可先体验框架，遇到 `Result`、模块或 async 不熟悉时，可以先把它们看作工具，之后再回到路线中的相关主题深入学习。成为高级工程师还需要反复练习设计、调试、代码审查和取舍，而不只是记住语法。

## A · 从数据到判断

**问题：59 分不及格，101 分也“不及格”吗？** 如果把两者都打印成“不及格”，录入错误就被悄悄当成了真实成绩。先解决这个小问题，再认识 Rust 的写法。

零基础可从这里开始。打开 [成绩分类的源码](lessons/01-basics/src/main.rs)，先读 `main`，不要从第一行硬啃类型。以下命令在仓库根目录执行：

```bash
cargo run --manifest-path lessons/01-basics/Cargo.toml
cargo test --manifest-path lessons/01-basics/Cargo.toml classifies_boundary_scores
```

### A1 · 读懂第一轮循环

```rust
let scores: [u8; 3] = [42, 73, 100];
for score in scores {
    let label = classify(score);
    println!("{score}: {label:?}");
}
```

1. `let` 给值起名字。冒号后是类型，`[u8; 3]` 是**恰好三个**无符号 8 位整数的数组。给数组加第四项却不改 `3`，编译器就能发现长度不符。
2. `for` 每轮取出一个值。第一轮 `score` 是 `42`，调用函数得到 `label`，最后打印 `42: Some("不及格")`。`println!` 是宏；`:?` 让它显示便于调试的结构，所以你能看见 `Some`。
3. `let` 默认不可变。试在循环前插入 `scores[0] = 59;`，读报错中关于 `mut` 的建议。要**修改同一个值**用 `let mut scores`；如果只想替换示例，直接改初始数组即可，不必开放修改权限。

### A2 · 一个函数能承诺什么

把 `fn classify(score: u8) -> Option<&'static str>` 从左到右读：接收一个 `u8`，返回“可能有，也可能没有的文字标签”。`&str` 是一段字符串的视图；这里的 `"及格"` 是字面量，内容在整个程序运行期间都有效，故可写 `&'static str`。这不要求所有字符串都活这么久。

| 输入 | `score > 100` | `score >= 60` | 返回值 |
| --- | --- | --- | --- |
| 59 | 否 | 否 | `Some("不及格")` |
| 60 | 否 | 是 | `Some("及格")` |
| 101 | 是 | 不再判断 | `None` |

`u8` 能表示 0 到 255，**类型能容纳不代表业务接受**。如果先判断 `>= 60`，101 就会误判为及格。`Option` 的两种情况让“没有有效标签”和“有标签但不及格”不再混淆。

Rust 的 `if` 可以产生值。这里整个 `if / else if / else` 是函数最后的表达式，三个分支都产生相同类型的值。试给最后一个 `Some("不及格")` 加上分号：分支现在得到空元组 `()`，不再是 `Option`。看完类型不匹配的提示，再去掉分号。

### A3 · 第一次让测试变红

`#[cfg(test)]` 里的模块只在测试构建时编译，`use super::*` 引入上层的函数。测试用 `assert_eq!(实际值, 期望值)` 比较结果，不需要解析屏幕上的文字。

1. 把 `scores` 换成 `[59, 60, 101]`，先写下预测再运行。改样例不会改判分规则。
2. 故意把 `>= 60` 改成 `> 60`，重新执行上面的测试。找到失败的断言：左边是 `Some("不及格")`，右边是 `Some("及格")`。为什么 59 和 61 都查不出这个错误？
3. 恢复 `>=`，在原测试中补一行 `assert_eq!(classify(255), None);`。确认测试通过后，再挑战下面的需求。

**挑战：改成四档。** 90–100 优秀，80–89 良好，60–79 及格，0–59 不及格。先为 79、80、89、90 写断言；原来 100 的期望也要随需求改成“优秀”。保留无效输入的测试。

<details>
<summary>写完再对照：为什么这样排分支？</summary>

```rust
match score {
    0..=59 => Some("不及格"),
    60..=79 => Some("及格"),
    80..=89 => Some("良好"),
    90..=100 => Some("优秀"),
    _ => None,
}
```

用它替换 `classify` 内的 `if` 表达式。`match` 从上往下找第一个匹配项，`..=` 包含两个端点，`_` 接住其余值。编译器要求覆盖所有可能，但它不知道学校的规则；把 89 划给优秀仍能编译，这就是边界测试的价值。

</details>

**过关自测**：不看代码说出 `59`、`101` 和 `-1` 的差别。前两个能传给函数；`-1` 根本不是 `u8`。那用户在终端键入 `-1` 时该怎么办？

## B · 从输入到错误模型

**目标：让用户知道该改数字格式，还是改分数范围。** 认识函数和分支即可；无需修改 A 的代码。[独立命令行实验](lessons/01-basics/examples/parse_score.rs) 与成绩分类共用 Cargo 包，但没有互相调用。

```bash
cargo run --manifest-path lessons/01-basics/Cargo.toml --example parse_score -- " 73 "
cargo run --manifest-path lessons/01-basics/Cargo.toml --example parse_score -- -1
cargo test --manifest-path lessons/01-basics/Cargo.toml --example parse_score
```

### B1 · 分开处理缺失和错误

`--` 之后的参数交给程序。`args().nth(1)` 跳过位置 0 的程序名，取第一个用户参数。它的类型是 `Option<String>`：有参数时 `let Some(raw) = ... else { ... };` 取出字符串，没有时走 `else`，打印用法并提前退出。**没传参数**和**传了空字符串 `""`**不是一回事。

### B2 · 用结构体和枚举表达规则

`struct Score { points: i32 }` 用命名字段描述成功结果；`enum ScoreError` 描述互斥的失败原因。`Result<Score, ScoreError>` 要么是 `Ok(分数)`，要么是 `Err(原因)`。对比 A 的 `None`，调用方现在能按原因给出建议。先用有符号整数，才能保留负数供错误提示使用。

| 参数文本 | 去空白并解析为 `i32` | 范围判断后的结果 |
| --- | --- | --- |
| `" 73 "` | `73` | `Ok(Score { points: 73 })` |
| `"-1"` | `-1` | `Err(OutOfRange(-1))` |
| `"59.5"` 或 `"2147483648"` | 不是整数写法或超出 `i32` 范围 | `Err(InvalidInteger)`，未进入范围判断 |

### B3 · 追踪一次提前返回

```rust
let points = raw.trim().parse::<i32>().map_err(|_| ScoreError::InvalidInteger)?;
```

- `trim` 取去掉首尾空白的视图；`parse::<i32>()` 指定目标类型，返回的还不是整数，而是一个 `Result`。
- `map_err` 只转换失败一侧。`|_| ...` 是一个忽略传入参数的匿名函数（闭包）。这里丢弃了标准库的具体解析错误，换来统一提示；若要区分溢出与格式错误，就要保留更多信息。
- 在这个返回 `Result` 的函数里，`?` 遇到 `Ok(n)` 取出 `n`，遇到 `Err` 就把错误向调用方返回。它不打印、不重试，也不同于出错时会 panic 的 `unwrap()`。

`main` 再用 `match` 分别处理成功和两类错误。正常结果走标准输出，错误走标准错误并返回失败退出码；因此上面第二条命令**应该失败**。解析函数不决定如何展示结果，未来 Web 接口也可以选择把同一类错误映射成 HTTP 状态码。

**动手：为空白输入增加单独提示。** 在 `tests` 模块添加一个测试，里面写 `assert_eq!(parse_score("  "), Err(ScoreError::Empty));`。先看编译器报错，再依次补齐类型和行为。

<details>
<summary>提示与验收</summary>

增加 `Empty` 变体后，编译器会指出 `main` 中的 `match` 漏了一种情况。补上分支后，测试仍会失败：要在解析前判断 `raw.trim().is_empty()`。原测试把 `""` 放在了 `InvalidInteger` 那一组；把它移到新测试里，保留对 `"abc"`、小数和溢出的检查。最后分别试不传参数、传 `""`、传 `-1`，应该得到三种不同提示。

</details>

## C · 所有权与借用实验室

**问题：原文被释放之后，首词和词频表还能用吗？** 两个函数都接收 `&str`，答案却不一样。认识函数和 `Option` 即可，本节不依赖成绩项目。

[打开实验讲义与反例](lessons/02-ownership/src/lib.rs) · [查看调用方](lessons/02-ownership/src/main.rs)

```bash
cargo run --manifest-path lessons/02-ownership/Cargo.toml
cargo test --manifest-path lessons/02-ownership/Cargo.toml --doc -- --show-output
cargo doc --manifest-path lessons/02-ownership/Cargo.toml --no-deps --open
```

最后一条命令会在本机浏览器中打开库文档，点 `first_word` 读借用实验。`src/lib.rs` 里的 `pub` 函数对外可见，`src/main.rs` 用 `use ownership::{...}` 引入它们。文档里的 Rust 代码块也是测试，标记 `compile_fail` 的反例要被编译器**拒绝**才通过。看到 `error` 先别慌，检查最后的 `test result`。

### C1 · 移动的是所有权，不是变量名

`String::from("rust book")` 创建拥有 UTF-8 内容的字符串。可以把 `String` 想成管理一块缓冲区的句柄，记录地址、长度和容量。离开作用域时，由所有者负责释放资源。

| 操作 | 随后还能用原绑定吗？ | 原因 |
| --- | --- | --- |
| `let b = a;`（`a` 是 `u8`） | 能 | `u8` 实现了 `Copy`，赋值后两边都有值 |
| `let b = text;`（`text` 是 `String`） | 不能直接读原值 | 所有权移动给 `b`，不需要复制整段文字 |
| `let b = &text;` | 能共享读取 | `b` 借用，不负责释放原文 |
| `let b = text.clone();` | 能 | 两个独立的 `String`，代价是复制内容 |

找到输出里的 **E0382**。先指认“在哪一行移动、在哪一行又读了旧绑定”。若只想读文本，选借用；若之后只用新名字，直接用新绑定即可。不要一看到移动错误就加 `clone()`。

### C2 · 为什么读写顺序能决定编译结果

`String` 拥有内容，`&str` 是指向一段有效 UTF-8 的共享切片，记录起点和字节长度。把 `&text` 传给需要 `&str` 的函数时，Rust 可以自动把 `&String` 转成 `&str`，不复制内容。这样函数也能接收字符串字面量。

```text
读：first_word(&text)  ───────────────→  使用 first
写：                    push_str(...)               ← 借用重叠，E0502

读：first_word(&text)  →  最后一次使用 first
写：                                          push_str(...)  ← 可以编译
```

访问同一份数据时，可以有多个共享借用 `&T`，或者一个独占借用 `&mut T`。`push_str` 需要后者，追加时缓冲区还可能换地址。即使容量足够、不发生搬迁，这条借用规则也成立。`let mut text` 只是允许修改，并不会消除借用冲突。

**动手**：在 `main` 中给 `text` 加 `mut`，把 `text.push_str(" today");` 放在取得 `first` 之后、打印它之前。执行 `cargo check --manifest-path lessons/02-ownership/Cargo.toml`，沿着 E0502 的三个标记找出借用、修改和后续读取。把追加移到最后一次读取 `first` 之后再检查。需要更多解释可运行 `rustc --explain E0502`。

### C3 · 生命周期表达的是关系

`fn first_word(text: &str) -> Option<&str>` 只有一个输入引用，编译器能省略生命周期标注。写全就是 `fn first_word<'a>(text: &'a str) -> Option<&'a str>`。它告诉调用方：**返回的切片不能比借来的文本活得更久**，而不是让文本多活一会儿。

**过关实验**：看 E0597 的内外两层花括号。如果必须在原文释放后保留首词，又不想复制全文，该在什么时候做什么？

<details>
<summary>对照：只复制还需要的部分</summary>

在内层、`text` 还有效时写 `first = first_word(&text).map(str::to_owned);`。`Option::map` 只在 `Some` 时转换里面的值，得到 `Option<String>`。外层可用 `assert_eq!(first.as_deref(), Some("rust"));` 比较内容。如果原文可以活到最后，直接保留切片更简单。

</details>

## D · 迭代器与集合

**问题：怎样统计词频，又让调用方自由释放原文？** 需要知道 `&str` 借用文本、`String` 拥有文本。可直接读 [word_counts 和单元测试](lessons/02-ownership/src/lib.rs)，实验只用标准库。

```bash
cargo test --manifest-path lessons/02-ownership/Cargo.toml --lib
cargo run --manifest-path lessons/02-ownership/Cargo.toml
```

### D1 · 迭代器不是一袋已经切好的词

`split_whitespace()` 返回迭代器，按需交出 `&str`，不必先收集成数组。`Iterator` 是一个 trait（对行为的约定），其中 `next(&mut self)` 既要推进位置，也要用 `Option` 表达还有没有下一项。`first_word` 只取一次；`word_counts` 的 `for` 则取到 `None` 为止。

对 `"  rust\trust safe "` 手推四次 `next()`：`Some("rust")` → `Some("rust")` → `Some("safe")` → `None`。多个空白不会产生空词。它按 Unicode 空白切分，不会替你给中文断词，也不移除标点。

### D2 · 拆开一次哈希表更新

`HashMap<K, V>` 用泛型表示键和值的类型。这里 `K` 是 `String`，`V` 是适合计数的 `usize`。键需要支持相等比较和哈希（`Eq`、`Hash`），这样表才能找到同一个词。`HashMap::new()` 没写类型，编译器能从插入操作和函数返回类型推断。

```rust
let count = counts.entry(word.to_owned()).or_insert(0);
*count += 1;
```

| 当前词 | `entry` 找到什么 | `or_insert(0)` 给出的可变引用指向 | 写回之后 |
| --- | --- | --- | --- |
| 第一个 `rust` | 空位 | 新插入的 0 | `rust: 1` |
| 第二个 `rust` | 已有键 | 原来的 1，没有重置 | `rust: 2` |
| `safe` | 空位 | 新插入的 0 | `safe: 1` |

`count` 是 `&mut usize`，`*count` 指向表里那一格，所以修改能保留下来。查询的 `counts.get("rust")` 则返回 `Option<&usize>`：`Some(&2)` 借出计数，`None` 表示键不存在。要展示数字而不是调试结构，可用 `counts.get("rust").copied().unwrap_or(0)`；这会有意把“缺失”显示为 0。

### D3 · 为独立的结果付出多少复制成本

对照 C 的首词，词频表用 `word.to_owned()` 复制键，因而可以独立于原文存在。代价是调用 `entry` **之前**就构造了 `String`，重复词也会做这一步。如果表只在原文有效时使用，能否改用 `HashMap<&str, usize>`？

**挑战**：在库里另写 `word_counts_borrowed`，不要改掉原函数的承诺。先验证 `"rust rust"` 仍得到 2，再像 `word_counts` 的文档测试那样把原文放进内层作用域，试着在外面读取表。

<details>
<summary>参考实现与取舍</summary>

```rust
pub fn word_counts_borrowed(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}
```

只借用键省去了每个词的字符串复制，哈希表本身仍要分配空间。外层读取应该遇到 E0597。一次性处理同一份长文本适合借用；逐行复用输入缓冲区、最后合并所有行的计数时，自有键更容易管理。

</details>

**过关自测**：为另一个函数增加“仅忽略 ASCII 大小写”的测试。`"Rust rust Rust!"` 应有两个键，`rust` 计数为 2，`rust!` 为 1。想想为什么把 `to_ascii_lowercase()` 的临时结果借给表行不通，而直接把它作为 `String` 键却可以。

## E · 单线程上的异步协作

**问题：只有一个线程，等消息的人会不会把发消息的人堵住？** 需要会读 `Result` 和 `?`；不需要会 HTTP。[Tokio 实验](lessons/03-web-api/examples/greeting_channel.rs) 不用端口、定时器或外部服务。

```bash
cargo run --manifest-path lessons/03-web-api/Cargo.toml --example greeting_channel
cargo test --manifest-path lessons/03-web-api/Cargo.toml --example greeting_channel
```

### E1 · 调用异步函数得到什么

先找 `let response = greet(receiver);`。虽然这一行在 `println!("准备完毕")` 之前，一次运行却是这样：

```text
准备完毕
等待名字
发送名字
Hello, Rust!
```

`async fn` 调用时先产生一个 **Future**（表示尚待推进的计算），不会立刻进入函数体。`#[tokio::main(flavor = "current_thread")]` 为 `main` 建立单线程运行时，由它驱动异步计算。`.await` 等的是结果，不是“另开一个线程”。如果结果已就绪，就直接继续；否则当前计算可以暂停，把执行机会让出去。

### E2 · 手推一次发送与唤醒

`oneshot::channel()` 给出配对的发送端和接收端，只传一个值。`tokio::join!` 同时推进两个 Future，并按**参数顺序**返回各自的结果。下面是一种执行过程：

| 时刻 | 接收分支 `response` | 发送分支 `delivery` |
| --- | --- | --- |
| 建立 | 持有接收端，还没执行函数体 | 持有发送端和名字 |
| 等待 | `receiver.await` 暂时取不到值，登记唤醒方式 | 有机会执行 |
| 发送 | 可以再次被轮询 | `send(name)` 把 `String` 的所有权交给通道 |
| 汇合 | 得到名字，构造 `Ok("Hello, Rust!")` 对应的结果 | 已完成，返回 `()` |

两个分支在同一个任务里**并发**推进，不需要同时在两个核心上**并行**运行。如果先 `response.await`，等它结束才开始发送，而发送端还活着，就会一直等下去。换成耗时的同步计算也不会因为加上 `async` 就自动让出线程。

### E3 · 消息没来，是空值还是错误

`let name = receiver.await?;` 可以拆成两步：`.await` 得到 `Result<String, RecvError>`，`?` 才取出名字或提前返回。读测试 `closed_sender_is_an_error_not_an_empty_name`：`drop(sender)` 主动关闭发送端，接收端不会永远等待，而会报告没有收到消息。

**动手**：仿照 `delivers_the_name_on_one_thread` 新写一个 `#[tokio::test]`，输入 `String::new()`。先预测它与关闭发送端有何不同，再运行测试。只验证结果，不依赖日志的交错顺序。

<details>
<summary>验收：空名字由谁负责？</summary>

`assert_eq!(exchange(String::new()).await.unwrap(), "Hello, !");` 能通过。空字符串也是成功传递的值；通道只负责传送，不负责判定名字是否合理。下一节把这条业务规则放到请求处理函数里。

</details>

## F · 从请求到响应

**问题：同样返回 400，为什么有的请求根本没进 `greet`？** 能读结构体、`Result` 和 `.await` 就能开始。[服务和测试](lessons/03-web-api/src/main.rs) 与 E 的实验互不依赖。[依赖清单](lessons/03-web-api/Cargo.toml) 里 Tokio 提供运行时和网络，Axum 负责路由与提取参数，Serde 负责数据类型转换，Tower 用于测试服务。

### F1 · 先观察一条成功请求

先跑不占端口的测试，第二条命令才会启动本地服务：

```bash
cargo test --manifest-path lessons/03-web-api/Cargo.toml --bin web_api
cargo run --manifest-path lessons/03-web-api/Cargo.toml
```

服务只监听本机 `127.0.0.1:3000`。另开终端，`-i` 让 curl 连响应头一起显示，`-d` 在这里发送 POST 请求：

```bash
curl -i http://127.0.0.1:3000/health
curl -i -H 'content-type: application/json' \
  -d '{"name":" Rust "}' http://127.0.0.1:3000/greet
```

第一个请求得到纯文本 `ok`。第二个得到 `200`、`application/json` 和 `{"message":"Hello, Rust!"}`。注意空格消失在哪里：

```mermaid
flowchart LR
    R["POST /greet"] --> A["Axum 路由"]
    A --> J["Json 提取器 + Serde"]
    J -->|成功| H["greet: trim 与长度检查"]
    J -->|失败| X["框架拒绝请求"]
    H --> M["状态码 + Json(Message)"]
    M --> S["序列化为 HTTP 响应"]
```

### F2 · 沿着类型读框架

1. **启动**：`TcpListener::bind(...).await?` 等待绑定地址，端口占用等错误由 `?` 传给 `main` 的调用方。`Box<dyn std::error::Error>` 允许入口统一返回不同的错误类型。`axum::serve` 把连接交给路由。
2. **选路**：`app()` 只构造路由，不绑定端口。`post(greet)` 注册函数，等请求到来时才调用，和立即调用 `greet(...)` 不同。
3. **输入**：`Json(request): Json<GreetRequest>` 的冒号右边是提取器类型，左边是解构模式，取出里面的 `request`。`#[derive(Deserialize)]` 让 Serde 能按结构体字段从数据中还原实例。缺少必需的 `name: String` 就无法构造实例。
4. **业务**：`trim()` 借用去掉两端空白后的切片。`name.len()` 数 UTF-8 字节，`name.chars().count()` 数 Unicode 标量值。`"学"` 是 3 字节、1 个标量值。组合表情可能包含多个标量值，这里并不计算用户感知的字形数量。
5. **输出**：`format!` 生成自有的 `String`，不再依赖请求的寿命。`#[derive(Serialize)]` 使 `Message` 可序列化；Axum 将 `(StatusCode, Json<Message>)` 转成带状态码、响应头和 JSON 正文的响应。

### F3 · 区分路由、格式和业务错误

对照下面两次调用的 `Content-Type` 和正文。完成后在服务终端按 `Ctrl+C` 停止；如果本机端口已占用，仍可独立运行上述测试。

```bash
curl -i -H 'content-type: application/json' \
  -d '{' http://127.0.0.1:3000/greet
curl -i -H 'content-type: application/json' \
  -d '{"name":"  "}' http://127.0.0.1:3000/greet
```

| 实验（默认 `POST /greet`，请求为 JSON） | 结果 | 由谁决定 |
| --- | --- | --- |
| `GET /course`（练习前）或 `GET /greet` | 404 或 405 | 路由：路径不存在，或方法不匹配 |
| 请求头改成 `Content-Type: text/plain` | 415 | 提取器：媒体类型不符合要求 |
| `{` | 400，纯文本 | 提取器：JSON 语法不完整 |
| `{}` 或 `{"name":42}` | 422 | 提取器：JSON 合法，但还原不出 `GreetRequest` |
| `{"name":"  "}` 或去空白后超过 100 个标量值 | 400，JSON | `greet`：名字不符合业务规则 |
| `{"name":" Rust "}` | 200，JSON | `greet`：校验通过 |

这是当前示例、锁定依赖和默认拒绝响应的行为，不是所有框架的通用规定。只修改 `greet` 函数体无法统一前面几种错误的正文，因为它们在进入函数体之前已经返回了。

### F4 · 不开端口也能测 HTTP

读 `post_greet`：先构造有方法、路径、头和正文的 `Request`，再用 Tower 的 `app().oneshot(request).await` 把一个请求交给路由。这里的 `oneshot` 是一次服务调用，**不是** E 中的 Tokio 通道。它会经过真实的路由和提取器，但不测试 TCP 绑定。`to_bytes(response.into_body(), 1024)` 中的上限只约束测试读取的响应，不是服务的请求大小限制。

```bash
cargo test --manifest-path lessons/03-web-api/Cargo.toml greet_route_rejects
```

**挑战：从失败的测试出发加一个端点。** 在 `tests` 中复制 `health_route_returns_ok` 并改名，把请求改为 `GET /course`，期望 200 和正文 `Rust 101`。先确认失败在 404，再修改 `app()`，重跑本节全部测试，最后重启服务用 `curl -i http://127.0.0.1:3000/course` 检查。

<details>
<summary>提示与代码审查清单</summary>

可以在 `Router::new()` 后加 `.route("/course", get(|| async { "Rust 101" }))`。这里返回纯文本；如果约定返回 JSON，测试也要检查 `Content-Type` 和 JSON 正文。复核原有健康检查、非法 JSON、空白名字及 100/101 个汉字的边界测试仍通过。

</details>

## 继续学习

- [The Rust Programming Language](https://doc.rust-lang.org/book/)：系统学习语言与示例。
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) 和 [Rustlings](https://github.com/rust-lang/rustlings)：更多动手练习。
- [Rust 2024 Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)：了解 edition 的变化。
- [Tokio 教程](https://tokio.rs/tokio/tutorial)、[Axum 文档](https://docs.rs/axum/latest/axum/)、[Serde 指南](https://serde.rs/)：学习生态库时以当前官方文档为准。

建议每次只学习 25 分钟：先运行，再修改，最后用自己的话记下一个收获和一个疑问。编译错误是反馈，不是失败；允许自己慢一点。
