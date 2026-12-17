//! 手动运行的 Windows 联网测试。只读取网页，不改动用户的离线文章。
use super::{Browser, Event, reading};
use eframe::egui::{Context, ViewportCommand};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use winit::platform::windows::EventLoopBuilderExtWindows;

struct Check {
    started: Instant,
    browser: Option<Browser>,
    success: Arc<AtomicBool>,
    searching: bool,
    next_read: Instant,
}

impl eframe::App for Check {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if self.started.elapsed() > Duration::from_secs(40) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let browser = self.browser.get_or_insert_with(|| {
            Browser::open(frame, &crate::wiki::TOPICS[6].chinese(), [0, 0, 720, 480]).unwrap()
        });
        ctx.request_repaint_after(Duration::from_millis(200));
        if self.next_read <= Instant::now() {
            browser.save().unwrap();
            self.next_read = Instant::now() + Duration::from_secs(2);
        }
        for event in browser.events.try_iter() {
            match event {
                Event::Title(title) => println!("网页标题 {title}"),
                Event::Saved(data) => {
                    let Ok(article) = serde_json::from_str::<reading::Article>(&data) else {
                        continue;
                    };
                    println!(
                        "{}  正文长度 {}  {}",
                        article.title,
                        article.text.len(),
                        article.url
                    );
                    if !self.searching
                        && article.title == "ServerUtilities"
                        && article.text.contains("区块")
                    {
                        self.searching = true;
                        browser
                            .view
                            .load_url(&reading::search("蒸汽").unwrap())
                            .unwrap();
                    } else if self.searching
                        && !article.text.trim().is_empty()
                        && !article.url.contains("ServerUtilities")
                        && (article.title.contains("蒸汽") || article.text.contains("蒸汽"))
                    {
                        self.success.store(true, Ordering::Relaxed);
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
                Event::Link(_) => {}
            }
        }
    }
}

#[test]
#[ignore = "需要 Windows 桌面、WebView2 和网络"]
fn read_and_search() {
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(|builder| {
            builder.with_any_thread(true);
        })),
        ..Default::default()
    };
    let success = Arc::new(AtomicBool::new(false));
    let flag = success.clone();
    eframe::run_native(
        "GTNH 中文维基测试",
        options,
        Box::new(move |_| {
            Ok(Box::new(Check {
                started: Instant::now(),
                browser: None,
                success: flag,
                searching: false,
                next_read: Instant::now() + Duration::from_secs(2),
            }))
        }),
    )
    .unwrap();
    assert!(
        success.load(Ordering::Relaxed),
        "未读到文章及搜索结果，请检查网站验证和页面结构"
    );
}
