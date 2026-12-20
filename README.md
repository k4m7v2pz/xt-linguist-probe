# xt-linguist-probe

观测目标：一个小众/未知扩展名 `.xt` 的文件，在 GitHub 仓库首页的**语言统计栏（Languages bar）**里会不会单独占一个位置、显示成什么名字、什么颜色。

## 背景机制（先给结论）

GitHub 的语言统计由开源库 [github-linguist/linguist](https://github.com/github/linguist) 生成，语言清单来自它内置的 `languages.yml`。

- `.gitattributes` 里的 `linguist-language=XXX` **只能把文件改记到 Linguist 已经认识的语言**上（例如把 `.xt` 记成 Rust）；它**不能凭空定义一种新语言**。
- 如果扩展名 / 指定的语言名 Linguist 根本不认识，文件通常被归入 **Other**，语言栏里不会单独出现一格。
- 想让一种全新语言（含 `.xt`）在语言栏单独占位、带专属颜色，唯一正路是给 linguist 上游提 PR：在 `languages.yml` 登记语言名、扩展名、颜色，并附样例代码与语法 grammar。

## 四组对照

| 目录 | 文件 | 处理方式 | 预期观察 |
| --- | --- | --- | --- |
| `baseline/` | `main.rs` | 已知语言 Rust，不覆盖 | 作为基准，语言栏应出现 Rust |
| `plain-xt/` | `hello.xt` | `.xt` 不做任何 override | 未知扩展名；多半并入 Other，不单独成格 |
| `remap-known/` | `demo.xt` | `linguist-language=Rust` | 字节量应并入 Rust，不产生新格 |
| `remap-unknown/` | `sample.xt` | `linguist-language=XT`（虚构名） | 语言名不被认识；多半落 Other，看网页是否原样显示 `XT` |

## 怎么看结果

1. 打开仓库首页，右侧 **Languages** 一栏：色块 + 百分比 + 语言名。
2. 悬停色块看精确占比；点语言名可看按语言归类的文件列表。
3. 推送后 Linguist 通常在几分钟内重算；若语言栏长时间不变，刷新或等待即可。

## 复现实验

```bash
git clone git@github.com:k4m7v2pz/xt-linguist-probe.git
# 修改各组 .xt 文件内容后推送，观察语言栏变化
```
