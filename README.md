# GTNH Tools

用 Rust 和 eframe 编写的中文桌面工具，用于查阅 GTNH 中文维基、管理实例、备份存档和更新整合包。面向 Windows、macOS 和 Linux 桌面。

## 运行

使用发布包时先解压，再按对应系统启动。源码运行请使用稳定版 Rust，在项目目录执行 `cargo run --locked --release`。

| 平台 | 启动方式 | 运行环境 |
| --- | --- | --- |
| Windows | 双击 `GTNH-Tools.exe`，本地编译时为 `target\release\GTNH_tools.exe` | 内置网页使用 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) |
| macOS | 打开 `GTNH Tools.app` | 系统 WebKit。自动构建包使用本地签名，未经过 Apple 公证，系统可能拦截 |
| Linux | 解压 tar.gz 后运行 `./GTNH_tools` | GTK 3、WebKitGTK 4.1、中文字体。内置网页需要 X11 或 XWayland，打开文件夹使用 xdg-open |

Ubuntu 24.04 从源码构建前，可执行下列命令安装桌面依赖。使用 Wayland 桌面时也请确保 XWayland 可用。

```sh
sudo apt update
sudo apt install build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libx11-dev libxkbcommon-dev fonts-noto-cjk xdg-utils
```

## 中文维基

打开软件，直接点左侧「中文维基」即可查阅[中文站](https://gtnh.huijiwiki.com/wiki/首页)，无需添加实例。输入关键词后按回车，或点击「安装更新」「模组」「资源包」「配置」「开服」等入口。点击「保存此页」后就能在「离线阅读」里搜索正文。「返回工具」会回到刚才的管理页面。

也可以用 `cargo run --locked --release -- --wiki` 直接启动阅读界面。详见[阅读与离线使用](WIKI.md)。

## 实例管理

1. 点击「添加实例」，选择包含 `mods`、`config` 或 `saves` 的游戏目录。也支持选择 `.minecraft` 或 `minecraft` 的上级目录。
2. 从左侧选择实例，切换到世界存档、配置文件或模组目录。搜索范围是当前页列出的名称。修改文件后点击「刷新」。
3. 退出游戏后，点击「备份存档」或「备份配置」，选择保存位置。建议选择实例之外的文件夹。

工具根据文件夹结构识别实例。世界存档需要含有 `level.dat`。配置和模组页只列出目录第一层，配置备份包含整个 `config` 目录。

## 维基助手

在左侧选中实例，点击「维基助手」。可以搜索模组、安装资源包、调整污染设置和订阅维基文章。每次进入都会检查缓存是否需要更新，订阅的模组和资源包可按作者发布版本更新。详见 [维基助手使用说明](WIKI.md)。

## 更新整合包

选择当前实例，点击「更新整合包」，按玩法选择客户端或服务端。向导会自动查询正式版，支持 GTNH 官网和 Gaytnh 镜像。核对版本与 Java，点击「下载并继续」，无需重新选择目录。确认迁移内容后工具会先备份，再创建新版实例或生成供启动器导入的私人 ZIP。详见[更新入门](UPDATE.md)。

## 数据和备份

- 实例列表保存在数据目录的 `instances.json`。Windows 使用 `%LOCALAPPDATA%\GTNH Tools`，macOS 使用 `~/Library/Application Support/GTNH Tools`，Linux 使用 `$XDG_DATA_HOME/GTNH Tools`，默认为 `~/.local/share/GTNH Tools`。macOS 和 Linux 已有 `~/GTNH Tools` 时沿用旧目录。从列表移除实例会保留游戏文件。
- 每次备份会在目标目录下生成 `GTNH-<毫秒时间戳>\<世界名或 config>`，内容是未压缩的文件副本。请确认目标磁盘有足够空间。
- 工具遇到目录链接或文件链接时会停止复制。包含 `.partial` 的目录表示复制尚未完成，不能用来恢复。
- 手动备份的还原方式是先退出游戏，保留现有文件，再把世界副本复制到 `saves` 下，或将备份的 `config` 放回对应版本的实例根目录。更新向导另有独立备份和撤销功能。

## 代码导航

| 文件 | 职责 |
| --- | --- |
| `src/main.rs` | 启动桌面窗口 |
| `src/instance.rs` | 定位游戏目录，列出存档、配置和模组 |
| `src/library.rs` | 读取和保存实例列表 |
| `src/backup.rs` | 复制和检查备份目录 |
| `src/update/` | 更新规则、版本检查、解压、备份、组装和切换 |
| `src/update/download/` | 官方与镜像版本目录、流式下载、取消和 ZIP 检查 |
| `src/ui/wizard/` | 更新向导、后台任务和完成页 |
| `src/wiki/` | 中英文维基同步、推荐目录、文章订阅和 HTTPS 请求 |
| `src/addons/` | 获取项目版本、校验下载、安装和管理订阅 |
| `src/settings/` | 识别、备份和切换布尔配置 |
| `src/ui/center/` | 维基助手的页面和后台任务 |
| `src/ui/reader/` | 中文维基导航、内嵌网页和离线阅读界面 |
| `src/wiki/reading.rs` | 站内地址、查询和离线正文存取 |
| `src/ui/mod.rs` | 窗口状态和布局 |
| `src/ui/actions.rs` | 文件夹选择、移除确认和后台备份 |
| `src/ui/sidebar.rs`、`welcome.rs` | 侧栏和首次使用界面 |
| `src/ui/browser.rs`、`file_list.rs` | 实例页、搜索和列表 |
| `src/ui/theme.rs` | 中文字体和配色 |
| `src/tests.rs`、`src/ui/tests.rs` | 临时目录测试和无窗口界面测试 |

## 开发检查

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

如果 Windows 上的 rust-analyzer 占用了调试目录中的 DLL，可为 Cargo 命令指定独立目录，例如 `cargo test --target-dir target/verify`。

[桌面构建流程](.github/workflows/desktop.yml)在 GitHub Actions 上分别执行三个平台的格式检查、Clippy、测试和打包。成功后可在对应运行记录的 Artifacts 下载各平台构建产物。联网和图形窗口实测需要单独运行。
