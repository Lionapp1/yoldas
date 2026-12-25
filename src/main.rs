use std::{fs, path::PathBuf, time::Duration};

use chrono::Local;
use iced::{
    Alignment, Background, Border, Color, Element, Length, Task, Theme,
    widget::{button, column, container, row, scrollable, svg, text, text_input},
};
use serde::{Deserialize, Serialize};

const INK: Color = Color::from_rgb(0.11, 0.14, 0.20);
const MUTED: Color = Color::from_rgb(0.48, 0.52, 0.59);
const ACCENT: Color = Color::from_rgb(0.34, 0.31, 0.94);
const SIDEBAR: Color = Color::from_rgb(0.08, 0.09, 0.15);
const MAX_HISTORY_MESSAGES: usize = 12;
const MAX_REPLY_TOKENS: u32 = 700;
const SYSTEM_PROMPT: &str = "Sen Yoldaş'sın: Türkçe konuşan, nazik, net ve yardımsever bir yapay zekâ asistanısın. Yanıtları kısa ama faydalı tut; gerekirse maddeler kullan. Bilmediğinde uydurma, dürüstçe söyle.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Provider {
    Pollinations,
    Gemini,
}

#[derive(Debug, Clone)]
struct ModelOption {
    id: &'static str,
    label: &'static str,
    provider: Provider,
    note: &'static str,
}

const MODELS: &[ModelOption] = &[
    ModelOption { id: "openai-fast", label: "OpenAI Fast (ücretsiz)", provider: Provider::Pollinations, note: "Hızlı, anahtarsız" },
    ModelOption { id: "openai", label: "OpenAI (ücretsiz)", provider: Provider::Pollinations, note: "Dengeli, anahtarsız" },
    ModelOption { id: "openai-large", label: "OpenAI Large (ücretsiz)", provider: Provider::Pollinations, note: "Daha güçlü, anahtarsız" },
    ModelOption { id: "mistral", label: "Mistral (ücretsiz)", provider: Provider::Pollinations, note: "Hafif, anahtarsız" },
    ModelOption { id: "qwen-coder", label: "Qwen Coder (ücretsiz)", provider: Provider::Pollinations, note: "Kod için, anahtarsız" },
    ModelOption { id: "gemma", label: "Gemma (ücretsiz)", provider: Provider::Pollinations, note: "Hafif, anahtarsız" },
    ModelOption { id: "llama", label: "Llama (ücretsiz)", provider: Provider::Pollinations, note: "Genel amaçlı, anahtarsız" },
    ModelOption { id: "deepseek", label: "DeepSeek (ücretsiz)", provider: Provider::Pollinations, note: "Düşünme/sohbet, anahtarsız" },
    ModelOption { id: "grok", label: "Grok (ücretsiz)", provider: Provider::Pollinations, note: "Genel amaçlı, anahtarsız" },
    ModelOption { id: "phi", label: "Phi (ücretsiz)", provider: Provider::Pollinations, note: "Küçük ve hızlı, anahtarsız" },
    ModelOption { id: "gemini-2.5-flash-lite", label: "Gemini 2.5 Flash Lite (API anahtarı)", provider: Provider::Gemini, note: "Google Gemini, anahtar gerekir" },
    ModelOption { id: "gemini-2.0-flash", label: "Gemini 2.0 Flash (API anahtarı)", provider: Provider::Gemini, note: "Google Gemini, anahtar gerekir" },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ChatLine {
    role: String,
    text: String,
    #[serde(default)]
    time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Conversation {
    id: u64,
    title: String,
    lines: Vec<ChatLine>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    NewChat,
    SelectConversation(u64),
    OpenSettings,
    CloseSettings,
    InputChanged(String),
    KeyChanged(String),
    ModelChanged(String),
    UsePrompt(String),
    Send,
    ReplyReceived(u64, Result<String, String>),
}

struct App {
    conversations: Vec<Conversation>,
    active_conversation: Option<u64>,
    input: String,
    api_key: String,
    model: String,
    settings_open: bool,
    sending: Option<u64>,
    status: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            conversations: Vec::new(),
            active_conversation: None,
            input: String::new(),
            api_key: String::new(),
            model: "openai-fast".to_owned(),
            settings_open: false,
            sending: None,
            status: None,
        }
    }
}

impl App {
    fn load() -> Self {
        let mut app = Self::default();

        match read_history() {
            Ok(conversations) => {
                app.active_conversation = conversations.last().map(|conversation| conversation.id);
                app.conversations = conversations;
            }
            Err(error) => app.status = Some(error),
        }
        app
    }

    fn selected_provider(&self) -> Provider {
        provider_for_model(&self.model)
    }
}

fn provider_for_model(model: &str) -> Provider {
    let m = model.trim().to_lowercase();
    if m.starts_with("gemini-") {
        Provider::Gemini
    } else {
        Provider::Pollinations
    }
}

fn model_label(model: &str) -> String {
    let trimmed = model.trim();
    MODELS
        .iter()
        .find(|m| m.id == trimmed)
        .map(|m| m.label.to_owned())
        .unwrap_or_else(|| trimmed.to_owned())
}

fn main() -> iced::Result {
    iced::application(|| (App::load(), Task::none()), update, view)
        .title("Yoldaş — Yapay zekâ sohbeti")
        .theme(Theme::Light)
        .window_size(iced::Size::new(1240.0, 820.0))
        .centered()
        .run()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::NewChat => {
            let id = app
                .conversations
                .iter()
                .map(|conversation| conversation.id)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            app.conversations.push(Conversation {
                id,
                title: "Yeni sohbet".into(),
                lines: Vec::new(),
                error: None,
            });
            app.active_conversation = Some(id);
            app.input.clear();
            app.status = save_history(&app.conversations).err();
        }
        Message::SelectConversation(id) => {
            app.active_conversation = Some(id);
            app.input.clear();
            app.status = None;
        }
        Message::OpenSettings => app.settings_open = true,
        Message::CloseSettings => app.settings_open = false,
        Message::InputChanged(value) => app.input = value,
        Message::KeyChanged(value) => {
            app.api_key = value;
            if !app.api_key.trim().is_empty()
                && app
                    .status
                    .as_deref()
                    .is_some_and(|status| status.contains("API anahtarı"))
            {
                app.status = None;
            }
        }
        Message::ModelChanged(value) => {
            app.model = value;
            if provider_for_model(&app.model) == Provider::Pollinations {
                // no key needed
                if app.status.as_deref().is_some_and(|s| s.contains("API anahtarı")) {
                    app.status = None;
                }
            }
        }
        Message::UsePrompt(value) => app.input = value,
        Message::Send => {
            let prompt = app.input.trim().to_owned();
            if prompt.is_empty() || app.sending.is_some() {
                return Task::none();
            }
            let model = app.model.trim().to_owned();
            if model.is_empty() {
                app.settings_open = true;
                app.status = Some("Model alanı boş bırakılamaz.".into());
                return Task::none();
            }
            let provider = provider_for_model(&model);
            if provider == Provider::Gemini && app.api_key.trim().is_empty() {
                app.settings_open = true;
                app.status = Some("Gemini modelleri için Ayarlar'dan bir API anahtarı girin. Anahtarsız kullanım için ücretsiz Pollinations modellerinden birini seçin.".into());
                return Task::none();
            }

            if app.active_conversation.is_none() {
                let id = app
                    .conversations
                    .iter()
                    .map(|conversation| conversation.id)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                app.conversations.push(Conversation {
                    id,
                    title: "Yeni sohbet".into(),
                    lines: Vec::new(),
                    error: None,
                });
                app.active_conversation = Some(id);
            }
            let active_id = app.active_conversation.expect("conversation created above");
            app.input.clear();
            let history = {
                let conversation = app
                    .conversations
                    .iter_mut()
                    .find(|conversation| conversation.id == active_id)
                    .expect("active conversation exists");
                if conversation.title == "Yeni sohbet" {
                    conversation.title = prompt.chars().take(42).collect();
                }
                conversation.error = None;
                conversation.lines.push(ChatLine {
                    role: "user".into(),
                    text: prompt,
                    time: Local::now().format("%H:%M").to_string(),
                });
                conversation.lines.clone()
            };
            app.sending = Some(active_id);
            app.status = None;

            if let Err(error) = save_history(&app.conversations) {
                app.status = Some(error);
            }

            let key = app.api_key.clone();
            return Task::perform(
                async move { (active_id, ask_model(provider, &key, &model, &history).await) },
                |(id, result)| Message::ReplyReceived(id, result),
            );
        }
        Message::ReplyReceived(id, result) => {
            app.sending = None;
            match result {
                Ok(reply) => {
                    if let Some(conversation) = app
                        .conversations
                        .iter_mut()
                        .find(|conversation| conversation.id == id)
                    {
                        conversation.error = None;
                        conversation.lines.push(ChatLine {
                            role: "model".into(),
                            text: reply,
                            time: Local::now().format("%H:%M").to_string(),
                        });
                    }
                    app.status = save_history(&app.conversations).err();
                }
                Err(error) => {
                    if let Some(conversation) = app
                        .conversations
                        .iter_mut()
                        .find(|conversation| conversation.id == id)
                    {
                        conversation.error = Some(error);
                        app.status = save_history(&app.conversations).err();
                    } else {
                        app.status = Some(error);
                    }
                }
            }
        }
    }
    Task::none()
}

fn view(app: &App) -> Element<'_, Message> {
    let sidebar = sidebar(app);
    let content = if app.settings_open {
        settings_view(app)
    } else {
        chat_view(app)
    };

    row![sidebar, content]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn sidebar(app: &App) -> Element<'_, Message> {
    let brand = row![
        icon("sparkles", Color::WHITE, 26.0),
        column![
            text("Yoldaş").size(19).color(Color::WHITE),
            text("YAPAY ZEKÂ ASİSTANI")
                .size(9)
                .color(Color::from_rgb(0.65, 0.67, 0.76)),
        ]
        .spacing(2)
    ]
    .spacing(11)
    .align_y(Alignment::Center);

    let new_chat = sidebar_button("plus", "Yeni sohbet", Message::NewChat, true);
    let settings = sidebar_button("sliders", "Ayarlar", Message::OpenSettings, false);

    let mut history = column![
        text("SOHBETLER")
            .size(10)
            .color(Color::from_rgb(0.52, 0.55, 0.64))
    ]
    .spacing(12);
    if app.conversations.is_empty() {
        history = history.push(
            text("Henüz sohbet yok")
                .size(12)
                .color(Color::from_rgb(0.55, 0.57, 0.64)),
        );
    } else {
        for conversation in app.conversations.iter().rev() {
            let active = app.active_conversation == Some(conversation.id);
            history = history.push(
                button(text(&conversation.title).size(12).color(if active {
                    Color::WHITE
                } else {
                    Color::from_rgb(0.78, 0.79, 0.83)
                }))
                .width(Length::Fill)
                .padding(9)
                .style(move |_, _| button::Style {
                    background: Some(Background::Color(if active {
                        Color::from_rgb(0.20, 0.21, 0.30)
                    } else {
                        Color::from_rgb(0.13, 0.15, 0.22)
                    })),
                    text_color: Color::WHITE,
                    border: Border::default().rounded(8),
                    ..Default::default()
                })
                .on_press(Message::SelectConversation(conversation.id)),
            );
        }
    }

    let profile = row![
        container(text("Y").size(14).color(Color::WHITE))
            .width(34)
            .height(34)
            .center(Length::Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(ACCENT)),
                border: Border::default().rounded(12),
                ..Default::default()
            }),
        column![
            text("Kişisel alan").size(12).color(Color::WHITE),
            text("Ücretsiz plan")
                .size(10)
                .color(Color::from_rgb(0.62, 0.64, 0.72)),
        ]
        .spacing(2)
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    container(
        column![
            brand,
            container(new_chat).padding(iced::Padding {
                top: 30.0,
                ..Default::default()
            }),
            container(scrollable(history).height(Length::Fill)).padding(iced::Padding {
                top: 32.0,
                ..Default::default()
            }),
            iced::widget::Space::new().height(Length::Fill),
            settings,
            container(profile).padding(iced::Padding {
                top: 20.0,
                ..Default::default()
            }),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(250)
    .height(Length::Fill)
    .padding([26, 18])
    .style(|_| container::Style {
        background: Some(Background::Color(SIDEBAR)),
        ..Default::default()
    })
    .into()
}

fn sidebar_button<'a>(
    name: &'static str,
    label: &'static str,
    message: Message,
    highlighted: bool,
) -> Element<'a, Message> {
    let background = if highlighted {
        Color::from_rgb(0.16, 0.17, 0.25)
    } else {
        SIDEBAR
    };
    button(
        row![
            icon(
                name,
                if highlighted {
                    Color::WHITE
                } else {
                    Color::from_rgb(0.68, 0.69, 0.76)
                },
                17.0
            ),
            text(label).size(13).color(if highlighted {
                Color::WHITE
            } else {
                Color::from_rgb(0.78, 0.79, 0.83)
            }),
        ]
        .spacing(11)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([11, 12])
    .style(move |_, _| button::Style {
        background: Some(Background::Color(background)),
        text_color: Color::WHITE,
        border: Border::default().rounded(10),
        ..Default::default()
    })
    .on_press(message)
    .into()
}

fn chat_view(app: &App) -> Element<'_, Message> {
    let provider = app.selected_provider();
    let badge_text = match provider {
        Provider::Pollinations => format!("{} · Ücretsiz", model_label(&app.model)),
        Provider::Gemini => format!("{} · Gemini", model_label(&app.model)),
    };
    let header = row![
        column![
            text("Sohbet").size(17).color(INK),
            text("Düşüncelerin için sakin bir alan")
                .size(11)
                .color(MUTED),
        ]
        .spacing(3),
        iced::widget::Space::new().width(Length::Fill),
        container(
            row![
                container(text(" ").size(1))
                    .width(7)
                    .height(7)
                    .style(|_| container::Style {
                        background: Some(Background::Color(Color::from_rgb(0.24, 0.72, 0.52))),
                        border: Border::default().rounded(10),
                        ..Default::default()
                    }),
                text(badge_text)
                    .size(11)
                    .color(Color::from_rgb(0.22, 0.44, 0.36)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .style(|_| container::Style {
            background: Some(Background::Color(Color::from_rgb(0.91, 0.97, 0.94))),
            border: Border::default().rounded(20),
            ..Default::default()
        })
    ]
    .align_y(Alignment::Center);

    let active_lines = app
        .active_conversation
        .and_then(|id| {
            app.conversations
                .iter()
                .find(|conversation| conversation.id == id)
        })
        .map(|conversation| conversation.lines.as_slice())
        .unwrap_or(&[]);
    let conversation_error = app
        .active_conversation
        .and_then(|id| {
            app.conversations
                .iter()
                .find(|conversation| conversation.id == id)
        })
        .and_then(|conversation| conversation.error.as_deref());
    let conversation: Element<'_, Message> = if active_lines.is_empty() {
        welcome_view()
    } else {
        let mut messages = column![].spacing(20).width(Length::Fill);
        for line in active_lines {
            let is_user = line.role == "user";
            let bubble = container(
                column![
                    text(if is_user { "SEN" } else { "YOLDAŞ" })
                        .size(9)
                        .color(if is_user {
                            Color::from_rgb(0.75, 0.75, 1.0)
                        } else {
                            ACCENT
                        }),
                    text(line.text.as_str()).size(14).color(if is_user {
                        Color::WHITE
                    } else {
                        INK
                    }),
                ]
                .spacing(8),
            )
            .max_width(650)
            .padding([15, 18])
            .style(move |_| container::Style {
                background: Some(Background::Color(if is_user {
                    Color::from_rgb(0.25, 0.25, 0.73)
                } else {
                    Color::from_rgb(0.96, 0.96, 0.98)
                })),
                border: Border::default().rounded(16),
                ..Default::default()
            });
            let line_row = if is_user {
                row![iced::widget::Space::new().width(Length::Fill), bubble]
            } else {
                row![bubble, iced::widget::Space::new().width(Length::Fill)]
            };
            messages = messages.push(line_row);
        }
        if app.sending.is_some() && app.sending == app.active_conversation {
            messages = messages.push(text("Yoldaş düşünüyor…").size(12).color(MUTED));
        }
        scrollable(container(messages).width(Length::Fill).padding([30, 0]))
            .height(Length::Fill)
            .into()
    };

    let composer = column![
        row![
            text_input("Yoldaş’a bir şey sor…", &app.input)
                .size(14)
                .padding([13, 15])
                .style(|_, status| text_input::Style {
                    background: Background::Color(Color::WHITE),
                    border: Border {
                        color: if matches!(status, text_input::Status::Focused { .. }) {
                            ACCENT
                        } else {
                            Color::from_rgb(0.89, 0.89, 0.92)
                        },
                        width: 1.0,
                        radius: 12.0.into(),
                    },
                    icon: MUTED,
                    placeholder: Color::from_rgb(0.63, 0.65, 0.71),
                    value: INK,
                    selection: ACCENT,
                })
                .on_input(Message::InputChanged)
                .on_submit(Message::Send),
            button(icon("arrow-up", Color::WHITE, 18.0))
                .padding(12)
                .style(|_, _| button::Style {
                    background: Some(Background::Color(ACCENT)),
                    text_color: Color::WHITE,
                    border: Border::default().rounded(11),
                    ..Default::default()
                })
                .on_press(Message::Send),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        row![
            text("Ücretsiz modeller · düşük kullanım limiti")
                .size(10)
                .color(MUTED),
            iced::widget::Space::new().width(Length::Fill),
            text("Yanıtlar yapay zekâ tarafından oluşturulur")
                .size(10)
                .color(MUTED),
        ]
    ]
    .spacing(10);

    let notice_text = app.status.as_deref().or(conversation_error);
    let notice: Element<'_, Message> = if let Some(status) = notice_text {
        container(
            text(status)
                .size(12)
                .color(Color::from_rgb(0.69, 0.25, 0.25)),
        )
        .padding([10, 14])
        .width(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(Color::from_rgb(1.0, 0.94, 0.93))),
            border: Border::default().rounded(10),
            ..Default::default()
        })
        .into()
    } else {
        iced::widget::Space::new().height(0).into()
    };

    container(
        column![
            header,
            container(notice).padding(iced::Padding {
                top: 14.0,
                ..Default::default()
            }),
            conversation,
            container(composer).padding(iced::Padding {
                top: 16.0,
                ..Default::default()
            }),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .padding([24, 34])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Background::Color(Color::from_rgb(0.995, 0.995, 0.999))),
        ..Default::default()
    })
    .into()
}

fn welcome_view() -> Element<'static, Message> {
    let prompts = [
        ("sparkles", "Fikir üret", "Yeni projem için yaratıcı fikirler bul"),
        ("book", "Bir konuyu öğren", "Kuantum bilgisayarı basitçe açıkla"),
        ("code", "Birlikte kodla", "Rust ile küçük bir araç tasarlayalım"),
        ("shield", "Hızlı özet", "Bu metni kısa ve net özetle: ..."),
    ];

    let mut cards = row![].spacing(12).width(Length::Fill);
    for (icon_name, title, prompt) in prompts {
        cards = cards.push(
            button(
                column![
                    icon(icon_name, ACCENT, 20.0),
                    text(title).size(12).color(INK),
                    text(prompt).size(10).color(MUTED),
                ]
                .spacing(11)
                .align_x(Alignment::Start),
            )
            .width(Length::Fill)
            .padding(15)
            .style(|_, _| button::Style {
                background: Some(Background::Color(Color::WHITE)),
                text_color: INK,
                border: Border {
                    color: Color::from_rgb(0.91, 0.91, 0.94),
                    width: 1.0,
                    radius: 13.0.into(),
                },
                ..Default::default()
            })
            .on_press(Message::UsePrompt(prompt.to_owned())),
        );
    }

    container(
        column![
            icon("sparkles", ACCENT, 34.0),
            text("Merhaba, ben Yoldaş").size(30).color(INK),
            text("Bugün aklında ne var?").size(15).color(MUTED),
            container(cards).padding(iced::Padding { top: 24.0, ..Default::default() }),
        ]
        .spacing(12)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center(Length::Fill)
    .into()
}

fn settings_view(app: &App) -> Element<'_, Message> {
    let key_input = text_input("Gemini API anahtarı (yalnızca Gemini modelleri için)", &app.api_key)
        .secure(true)
        .size(14)
        .padding(13)
        .on_input(Message::KeyChanged);
    let model_input = text_input("Model adı (örn. openai-fast)", &app.model)
        .size(14)
        .padding(13)
        .on_input(Message::ModelChanged);

    let mut model_cards = column![].spacing(8);
    for m in MODELS {
        let active = app.model.trim() == m.id;
        let (bg, fg, sub) = if active {
            (Color::from_rgb(0.90, 0.92, 1.0), ACCENT, ACCENT)
        } else {
            (Color::WHITE, INK, MUTED)
        };
        model_cards = model_cards.push(
            button(
                row![
                    column![
                        text(m.label).size(12).color(fg),
                        text(m.note).size(10).color(sub),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    text(if active { "Seçili" } else { "Seç" }).size(11).color(if active { ACCENT } else { MUTED }),
                ]
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([10, 12])
            .style(move |_, _| button::Style {
                background: Some(Background::Color(bg)),
                text_color: fg,
                border: Border { color: if active { ACCENT } else { Color::from_rgb(0.90, 0.90, 0.93) }, width: 1.0, radius: 10.0.into() },
                ..Default::default()
            })
            .on_press(Message::ModelChanged(m.id.to_owned())),
        );
    }

    let provider_note = match app.selected_provider() {
        Provider::Pollinations => "Seçili model ücretsiz Pollinations üzerinden çalışır. API anahtarı gerekmez.",
        Provider::Gemini => "Seçili model Gemini içindir. Çalışması için geçerli bir Gemini API anahtarı gerekir.",
    };

    container(
        column![
            button(
                row![icon("arrow-left", ACCENT, 16.0), text("Sohbete dön").size(12).color(ACCENT)]
                    .spacing(8)
                    .align_y(Alignment::Center)
            )
            .padding([8, 0])
            .style(|_, _| button::Style { background: None, text_color: ACCENT, ..Default::default() })
            .on_press(Message::CloseSettings),
            container(iced::widget::Space::new().height(18)),
            icon("sliders", ACCENT, 28.0),
            text("Ayarlar").size(26).color(INK),
            text("Yoldaş’ı kendi kullanımına göre düzenle.").size(13).color(MUTED),
            container(iced::widget::Space::new().height(12)),
            container(
                column![
                    row![icon("shield", Color::from_rgb(0.18, 0.55, 0.40), 17.0), text("Ücretsiz ve anahtarsız").size(12).color(INK)]
                        .spacing(9)
                        .align_y(Alignment::Center),
                    text("Varsayılan olarak ücretsiz Pollinations modelleri kullanılır. Anahtar girmeden sohbet edebilirsin. İstersen Gemini anahtarı ekleyip Gemini modellerine geçebilirsin.")
                        .size(11)
                        .color(MUTED),
                ]
                .spacing(8),
            )
            .padding(15)
            .style(|_| container::Style {
                background: Some(Background::Color(Color::from_rgb(0.94, 0.97, 0.95))),
                border: Border::default().rounded(12),
                ..Default::default()
            }),
            container(iced::widget::Space::new().height(10)),
            text("Model seç").size(12).color(INK),
            scrollable(model_cards).height(Length::Fixed(260.0)),
            text("Özel model adı (elle yazabilirsin)").size(12).color(INK),
            model_input,
            text(provider_note).size(11).color(MUTED),
            container(iced::widget::Space::new().height(8)),
            text("Gemini API anahtarı (isteğe bağlı)").size(12).color(INK),
            key_input,
            text("Anahtar yalnızca bu uygulama açıkken bellekte tutulur; dosyaya kaydedilmez.")
                .size(11)
                .color(MUTED),
            text(format!("Düşük kullanım: son {} mesaj gönderilir, yanıt limiti {} token.", MAX_HISTORY_MESSAGES, MAX_REPLY_TOKENS))
                .size(11)
                .color(MUTED),
        ]
        .spacing(10)
        .width(Length::Fill)
        .max_width(700),
    )
    .padding([28, 42])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style { background: Some(Background::Color(Color::from_rgb(0.995, 0.995, 0.999))), ..Default::default() })
    .into()
}

fn icon(name: &str, color: Color, size: f32) -> Element<'static, Message> {
    let path = match name {
        "sparkles" => {
            "<path d=\"m12 3 1.9 5.8L20 11l-6.1 2.2L12 19l-1.9-5.8L4 11l6.1-2.2L12 3Z\"/><path d=\"m19 14 1.2 2.8L23 18l-2.8 1.2L19 22l-1.2-2.8L15 18l2.8-1.2L19 14Z\"/><path d=\"m5 2 .9 2.1L8 5l-2.1.9L5 8l-.9-2.1L2 5l2.1-.9L5 2Z\"/>"
        }
        "plus" => "<path d=\"M12 5v14M5 12h14\"/>",
        "sliders" => "<path d=\"M4 21v-7m0-4V3m8 18v-9m0-4V3m8 18v-5m0-4V3M2 14h4m4-6h4m4 8h4\"/>",
        "arrow-up" => "<path d=\"m5 12 7-7 7 7M12 19V5\"/>",
        "arrow-left" => "<path d=\"m12 19-7-7 7-7M19 12H5\"/>",
        "book" => {
            "<path d=\"M4 19.5A2.5 2.5 0 0 1 6.5 17H20\"/><path d=\"M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z\"/>"
        }
        "code" => "<path d=\"m16 18 6-6-6-6M8 6l-6 6 6 6m6-16-4 20\"/>",
        "shield" => {
            "<path d=\"M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Z\"/><path d=\"m9 12 2 2 4-4\"/>"
        }
        _ => "<circle cx=\"12\" cy=\"12\" r=\"8\"/>",
    };
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{path}</svg>",
        color_to_hex(color)
    );
    svg::Svg::new(svg::Handle::from_memory(svg.into_bytes()))
        .width(size)
        .height(size)
        .into()
}

fn color_to_hex(color: Color) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (color.r * 255.0) as u8,
        (color.g * 255.0) as u8,
        (color.b * 255.0) as u8
    )
}

fn history_path() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir()
        .ok_or_else(|| "Uygulama verileri için sistem klasörü bulunamadı.".to_owned())?;
    Ok(base.join("Yoldas").join("sohbetler.json"))
}

fn read_history() -> Result<Vec<Conversation>, String> {
    let path = history_path()?;
    match fs::read_to_string(path) {
        Ok(data) => serde_json::from_str(&data)
            .map_err(|error| format!("Sohbet geçmişi okunamadı: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("Sohbet geçmişi okunamadı: {error}")),
    }
}

fn save_history(conversations: &[Conversation]) -> Result<(), String> {
    let path = history_path()?;
    let parent = path
        .parent()
        .ok_or_else(|| "Sohbet geçmişi klasörü belirlenemedi.".to_owned())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("Sohbet geçmişi klasörü oluşturulamadı: {error}"))?;
    let data = serde_json::to_vec_pretty(conversations)
        .map_err(|error| format!("Sohbet geçmişi hazırlanamadı: {error}"))?;
    fs::write(path, data).map_err(|error| format!("Sohbet geçmişi kaydedilemedi: {error}"))
}

fn trimmed_history(history: &[ChatLine]) -> Vec<ChatLine> {
    let start = history.len().saturating_sub(MAX_HISTORY_MESSAGES);
    history[start..].to_vec()
}

async fn ask_model(provider: Provider, api_key: &str, model: &str, history: &[ChatLine]) -> Result<String, String> {
    let history = trimmed_history(history);
    match provider {
        Provider::Pollinations => ask_pollinations(model, &history).await,
        Provider::Gemini => ask_gemini(api_key, model, &history).await,
    }
}

async fn ask_pollinations(model: &str, history: &[ChatLine]) -> Result<String, String> {
    let mut messages: Vec<serde_json::Value> = Vec::with_capacity(history.len() + 1);
    messages.push(serde_json::json!({ "role": "system", "content": SYSTEM_PROMPT }));
    for line in history {
        let role = if line.role == "user" { "user" } else { "assistant" };
        messages.push(serde_json::json!({ "role": role, "content": line.text }));
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| format!("İstemci başlatılamadı: {error}"))?;
    let response = client
        .post("https://text.pollinations.ai/openai/chat/completions")
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({
            "model": model,
            "messages": messages,
            "max_tokens": MAX_REPLY_TOKENS,
            "temperature": 0.7
        }))
        .send()
        .await
        .map_err(|error| format!("Ücretsiz modele bağlanılamadı: {error}"))?;
    let status = response.status();
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Model yanıtı okunamadı: {error}"))?;
    parse_openai_style_reply(status, body)
}

fn parse_openai_style_reply(status: reqwest::StatusCode, body: serde_json::Value) -> Result<String, String> {
    if !status.is_success() {
        let message = body
            .pointer("/error/message")
            .and_then(serde_json::Value::as_str)
            .or_else(|| body.get("message").and_then(serde_json::Value::as_str))
            .unwrap_or("Bilinmeyen servis hatası");
        return Err(format!("Model isteği başarısız ({status}): {message}"));
    }
    body.pointer("/choices/0/message/content")
        .and_then(serde_json::Value::as_str)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Model yanıtında metin bulunamadı. Lütfen tekrar deneyin veya başka bir model seçin.".to_owned())
}

async fn ask_gemini(api_key: &str, model: &str, history: &[ChatLine]) -> Result<String, String> {
    let mut contents: Vec<serde_json::Value> = Vec::new();
    for line in history {
        contents.push(serde_json::json!({
            "role": line.role,
            "parts": [{"text": line.text}]
        }));
    }
    let endpoint =
        format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| format!("Gemini istemcisi başlatılamadı: {error}"))?;
    let response = client
        .post(endpoint)
        .header("x-goog-api-key", api_key)
        .json(&serde_json::json!({
            "system_instruction": { "parts": [{ "text": SYSTEM_PROMPT }] },
            "contents": contents,
            "generationConfig": { "maxOutputTokens": MAX_REPLY_TOKENS, "temperature": 0.7 }
        }))
        .send()
        .await
        .map_err(|error| format!("Gemini’ye bağlanılamadı: {error}"))?;
    let status = response.status();
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Gemini yanıtı okunamadı: {error}"))?;
    parse_gemini_reply(status, body)
}

fn parse_gemini_reply(
    status: reqwest::StatusCode,
    body: serde_json::Value,
) -> Result<String, String> {
    if !status.is_success() {
        let message = body
            .pointer("/error/message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("Bilinmeyen servis hatası");
        return Err(format!("Gemini isteği başarısız ({status}): {message}"));
    }
    body.pointer("/candidates/0/content/parts/0/text")
        .and_then(serde_json::Value::as_str)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "Gemini yanıtında metin bulunamadı. Güvenlik filtresi veya model yanıtı kontrol edilmeli."
                .to_owned()
        })
}

#[cfg(test)]
mod tests {
    use super::{App, ChatLine, MAX_HISTORY_MESSAGES, Message, parse_gemini_reply, parse_openai_style_reply, provider_for_model, trimmed_history, update, Provider};

    #[test]
    fn parses_gemini_text_response() {
        let response = serde_json::json!({
            "candidates": [{
                "content": {
                    "parts": [{"text": "Merhaba!"}]
                }
            }]
        });

        assert_eq!(
            parse_gemini_reply(reqwest::StatusCode::OK, response).unwrap(),
            "Merhaba!"
        );
    }

    #[test]
    fn surfaces_gemini_api_errors() {
        let response = serde_json::json!({
            "error": {"message": "Invalid API key"}
        });

        let error = parse_gemini_reply(reqwest::StatusCode::UNAUTHORIZED, response).unwrap_err();

        assert!(error.contains("401 Unauthorized"));
        assert!(error.contains("Invalid API key"));
    }

    #[test]
    fn missing_api_key_notice_clears_after_entering_a_key() {
        let mut app = App {
            status: Some("Sohbet etmek için önce Gemini API anahtarınızı ekleyin.".into()),
            ..App::default()
        };

        let _ = update(&mut app, Message::KeyChanged("test-key".into()));

        assert!(app.status.is_none());
    }

    #[test]
    fn empty_model_opens_settings_without_sending() {
        let mut app = App {
            input: "Merhaba".into(),
            model: "  ".into(),
            ..App::default()
        };

        let _ = update(&mut app, Message::Send);

        assert!(app.settings_open);
        assert_eq!(app.status.as_deref(), Some("Model alanı boş bırakılamaz."));
        assert!(app.sending.is_none());
    }

    #[test]
    fn pollinations_model_does_not_require_api_key() {
        let mut app = App {
            input: "Merhaba".into(),
            model: "openai-fast".into(),
            api_key: String::new(),
            ..App::default()
        };

        let _ = update(&mut app, Message::Send);

        assert!(app.sending.is_some());
        assert!(!app.settings_open);
    }

    #[test]
    fn gemini_model_requires_api_key() {
        let mut app = App {
            input: "Merhaba".into(),
            model: "gemini-2.5-flash-lite".into(),
            api_key: String::new(),
            ..App::default()
        };

        let _ = update(&mut app, Message::Send);

        assert!(app.settings_open);
        assert!(app.sending.is_none());
        assert!(app.status.as_deref().unwrap_or("").contains("API anahtarı"));
    }

    #[test]
    fn parses_openai_style_reply() {
        let response = serde_json::json!({
            "choices": [{"message": {"content": "Selam"}}]
        });
        assert_eq!(parse_openai_style_reply(reqwest::StatusCode::OK, response).unwrap(), "Selam");
    }

    #[test]
    fn trims_history_to_limit() {
        let mut history = Vec::new();
        for i in 0..(MAX_HISTORY_MESSAGES + 5) {
            history.push(ChatLine { role: "user".into(), text: format!("m{i}"), time: String::new() });
        }
        let trimmed = trimmed_history(&history);
        assert_eq!(trimmed.len(), MAX_HISTORY_MESSAGES);
        assert_eq!(trimmed.first().unwrap().text, "m5");
    }

    #[test]
    fn provider_detection() {
        assert_eq!(provider_for_model("openai-fast"), Provider::Pollinations);
        assert_eq!(provider_for_model("gemini-2.5-flash-lite"), Provider::Gemini);
    }
}
