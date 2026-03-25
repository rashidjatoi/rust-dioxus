use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        TodoApp {}
    }
}



#[derive(Clone, PartialEq)]
enum Priority { A, C, D }

impl Priority {
    fn label(&self) -> &'static str {
        match self {
            Priority::A => "A",
            Priority::C => "C",
            Priority::D => "D",
        }
    }
    fn color(&self) -> &'static str {
        match self {
            Priority::A => "bg-red-500",
            Priority::C => "bg-yellow-400",
            Priority::D => "bg-gray-400",
        }
    }
}

#[derive(Clone, PartialEq)]
struct TodoItem {
    text: String,
    done: bool,
    priority: Priority,
    project: Option<String>,
    due: Option<String>,
    recurrence: Option<String>,
}

#[component]
fn TodoApp() -> Element {

    let mut todos = use_signal(|| vec![
        TodoItem {
            text: "Email Deb".to_string(),
            done: false,
            priority: Priority::A,
            project: Some("Zapier".to_string()),
            due: Some("2025-01-08".to_string()),
            recurrence: None,
        },
        TodoItem {
            text: "Clear the inbox".to_string(),
            done: false,
            priority: Priority::A,
            project: None,
            due: None,
            recurrence: Some("1d".to_string()),
        },
        TodoItem {
            text: "Lubricate roller screens".to_string(),
            done: false,
            priority: Priority::C,
            project: Some("Home".to_string()),
            due: Some("2025-01-08".to_string()),
            recurrence: Some("3m".to_string()),
        },
        TodoItem {
            text: "Sort kitchen pantry".to_string(),
            done: false,
            priority: Priority::D,
            project: Some("Home".to_string()),
            due: None,
            recurrence: None,
        },
        TodoItem {
            text: "Organize bedroom cupboard".to_string(),
            done: false,
            priority: Priority::D,
            project: Some("Home".to_string()),
            due: None,
            recurrence: None,
        },
    ]);
    let mut input = use_signal(|| String::new());
    let mut priority = use_signal(|| Priority::A);
    let mut project = use_signal(|| String::new());
    let mut due = use_signal(|| String::new());
    let mut recurrence = use_signal(|| String::new());

    rsx! {
        div {
            class: "min-h-screen flex bg-gradient-to-b from-gray-900 to-gray-800",
            // Sidebar
            aside {
                class: "w-64 bg-gray-900 text-white p-4 flex flex-col gap-6 border-r border-gray-800 min-h-screen",
                h2 { class: "text-xl font-bold mb-2", "Attributes" }
                div { class: "mb-4", b { "Priority" }
                    div { class: "flex gap-2 mt-2", 
                        span { class: "bg-red-500 text-white rounded-full px-3 py-1 text-sm font-bold", "A" }
                        span { class: "bg-yellow-400 text-gray-900 rounded-full px-3 py-1 text-sm font-bold", "C" }
                        span { class: "bg-gray-400 text-gray-900 rounded-full px-3 py-1 text-sm font-bold", "D" }
                    }
                }
                div { class: "mb-4", b { "Projects" }
                    div { class: "flex gap-2 mt-2", 
                        span { class: "bg-purple-300 text-purple-900 rounded-full px-3 py-1 text-sm font-bold", "Home" }
                        span { class: "bg-purple-400 text-purple-900 rounded-full px-3 py-1 text-sm font-bold", "Zapier" }
                    }
                }
                div { class: "mb-4", b { "Due date" }
                    div { class: "flex gap-2 mt-2", 
                        span { class: "bg-gray-300 text-gray-900 rounded-full px-3 py-1 text-sm font-bold", "2025-01-08" }
                    }
                }
                div { class: "mb-4", b { "Recurrence" }
                    div { class: "flex gap-2 mt-2", 
                        span { class: "bg-gray-400 text-gray-900 rounded-full px-3 py-1 text-sm font-bold", "1d" }
                        span { class: "bg-gray-400 text-gray-900 rounded-full px-3 py-1 text-sm font-bold", "3m" }
                    }
                }
            }
            // Main content
            main {
                class: "flex-1 flex flex-col items-center p-8",
                h1 { class: "text-3xl font-bold mb-6 mt-4 text-white", "📝 Todo App" }
                form {
                    class: "flex flex-wrap gap-2 mb-6 w-full max-w-2xl items-end",
                    onsubmit: move |e| {
                        e.prevent_default();
                        let value = input().trim().to_string();
                        if !value.is_empty() {
                            todos.write().push(TodoItem {
                                text: value,
                                done: false,
                                priority: priority(),
                                project: if project().is_empty() { None } else { Some(project()) },
                                due: if due().is_empty() { None } else { Some(due()) },
                                recurrence: if recurrence().is_empty() { None } else { Some(recurrence()) },
                            });
                            input.write().clear();
                            project.write().clear();
                            due.write().clear();
                            recurrence.write().clear();
                        }
                    },
                    input {
                        r#type: "text",
                        class: "flex-1 rounded px-4 py-2 text-gray-900 focus:outline-none",
                        value: input,
                        placeholder: "Add a todo...",
                        oninput: move |e| input.set(e.value()),
                    }
                    select {
                        class: "rounded px-2 py-2 text-gray-900",
                        value: priority().label(),
                        oninput: move |e| {
                            let v = e.value();
                            priority.set(match v.as_str() {
                                "A" => Priority::A,
                                "C" => Priority::C,
                                "D" => Priority::D,
                                _ => Priority::A,
                            });
                        },
                        option { value: "A", "A" }
                        option { value: "C", "C" }
                        option { value: "D", "D" }
                    }
                    input {
                        r#type: "text",
                        class: "rounded px-2 py-2 text-gray-900",
                        value: project,
                        placeholder: "Project (optional)",
                        oninput: move |e| project.set(e.value()),
                    }
                    input {
                        r#type: "date",
                        class: "rounded px-2 py-2 text-gray-900",
                        value: due,
                        placeholder: "Due date",
                        oninput: move |e| due.set(e.value()),
                    }
                    input {
                        r#type: "text",
                        class: "rounded px-2 py-2 text-gray-900",
                        value: recurrence,
                        placeholder: "Recurrence (e.g. 1d, 3m)",
                        oninput: move |e| recurrence.set(e.value()),
                    }
                    button {
                        r#type: "submit",
                        class: "bg-blue-600 hover:bg-blue-700 text-white px-4 py-2 rounded font-semibold",
                        "Add"
                    }
                }
                // Grouped by priority (inline)
                for prio in [Priority::A, Priority::C, Priority::D] {
                    let group: Vec<_> = todos().iter().cloned().enumerate().filter(|(_, t)| t.priority == prio).collect();
                    if !group.is_empty() {
                        div {
                            class: "w-full max-w-2xl mb-6",
                            h2 { class: "text-lg font-bold mb-2 flex items-center gap-2", 
                                span { class: format!("{} text-white px-3 py-1 rounded-full", prio.color()), "{prio.label()}" }
                                "Priority"
                            }
                            ul {
                                class: "space-y-2",
                                for (i, todo) in group {
                                    li {
                                        key: "{i}-{todo.text}",
                                        class: "flex items-center justify-between bg-gray-700 rounded px-4 py-2 shadow",
                                        div {
                                            class: "flex items-center gap-2",
                                            input {
                                                r#type: "checkbox",
                                                checked: todo.done,
                                                onclick: move |_| {
                                                    todos.write()[i].done = !todos()[i].done;
                                                },
                                                class: "accent-blue-500 w-5 h-5 cursor-pointer"
                                            }
                                            span {
                                                class: if todo.done { "line-through text-gray-400" } else { "text-white" },
                                                "{todo.text}"
                                            }
                                            if let Some(proj) = &todo.project {
                                                span { class: "bg-purple-300 text-purple-900 rounded-full px-2 py-1 text-xs font-bold ml-2", "{proj}" }
                                            }
                                            if let Some(due) = &todo.due {
                                                span { class: "bg-gray-400 text-gray-900 rounded-full px-2 py-1 text-xs font-bold ml-2", "due: {due}" }
                                            }
                                            if let Some(rec) = &todo.recurrence {
                                                span { class: "bg-gray-500 text-gray-100 rounded-full px-2 py-1 text-xs font-bold ml-2", "rec: {rec}" }
                                            }
                                        }
                                        button {
                                            onclick: move |_| {
                                                todos.write().remove(i);
                                            },
                                            class: "ml-2 text-red-400 hover:text-red-600 font-bold text-lg",
                                            "✕"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if todos().is_empty() {
                    p { class: "text-gray-400 mt-8", "No todos yet. Add one above!" }
                }
            }
        }
    }
}
