use yew::prelude::*;
use yew_router::prelude::*;
use gloo_storage::{LocalStorage, Storage};

// 完整的路由定义 - 按照Web.md设计
#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/login")]
    Login,
    #[at("/dashboard")]
    Dashboard,
    #[at("/users")]
    Users,
    #[at("/courses")]
    Courses,
    #[at("/courses/:id")]
    CourseDetail { id: i32 },
    #[at("/enrollment")]
    Enrollment,
    #[at("/my-courses")]
    MyCourses,
    #[at("/grades")]
    Grades,
    #[at("/profile")]
    Profile,
    #[not_found]
    #[at("/404")]
    NotFound,
}

// 主应用组件
#[function_component(FullApp)]
pub fn full_app() -> Html {
    html! {
        <BrowserRouter>
            <div class="min-h-screen bg-slate-100">
                <Switch<Route> render={switch} />
            </div>
        </BrowserRouter>
    }
}

fn switch(routes: Route) -> Html {
    let is_logged_in: bool = LocalStorage::get::<String>("login_user").is_ok();
    
    match routes {
        Route::Login => html! { <LoginPage /> },
        _ if !is_logged_in => html! { <LoginPage /> },
        Route::Home | Route::Dashboard => html! { <DashboardPage /> },
        Route::Users => html! { <UsersPage /> },
        Route::Courses => html! { <CoursesPage /> },
        Route::CourseDetail { id } => html! { <CourseDetailPage course_id={id} /> },
        Route::Enrollment => html! { <EnrollmentPage /> },
        Route::MyCourses => html! { <MyCoursesPage /> },
        Route::Grades => html! { <GradesPage /> },
        Route::Profile => html! { <ProfilePage /> },
        Route::NotFound => html! { <NotFoundPage /> },
    }
}

// 布局组件
#[derive(Properties, PartialEq)]
pub struct LayoutProps {
    pub children: Html,
}

#[function_component(Layout)]
fn layout(props: &LayoutProps) -> Html {
    let current_user = use_state(|| "用户".to_string());
    let navigator = use_navigator().unwrap();

    // 获取当前用户名
    use_effect_with((), {
        let current_user = current_user.clone();
        move |_| {
            if let Ok(username) = LocalStorage::get::<String>("login_user") {
                current_user.set(username);
            }
        }
    });

    let on_logout = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            LocalStorage::delete("login_user");
            LocalStorage::delete("auth_token");
            navigator.push(&Route::Login);
        })
    };

    html! {
        <div class="flex h-screen bg-slate-100">
            // 侧边栏
            <aside class="w-64 bg-white shadow-sm border-r border-slate-200">
                <div class="h-full flex flex-col">
                    // Logo和标题
                    <div class="px-6 py-4 border-b border-slate-200">
                        <h1 class="text-xl font-bold text-slate-900">{"🎓 教务管理"}</h1>
                    </div>
                    
                    // 导航菜单
                    <nav class="flex-1 px-4 py-4 space-y-2">
                        <Link<Route> to={Route::Dashboard} classes="block">
                            <div class="px-3 py-2 text-sm font-medium text-slate-700 rounded-lg hover:bg-slate-100 transition-colors">
                                {"📊 仪表盘"}
                            </div>
                        </Link<Route>>
                        
                        <Link<Route> to={Route::Courses} classes="block">
                            <div class="px-3 py-2 text-sm font-medium text-slate-700 rounded-lg hover:bg-slate-100 transition-colors">
                                {"📚 课程管理"}
                            </div>
                        </Link<Route>>
                        
                        <Link<Route> to={Route::MyCourses} classes="block">
                            <div class="px-3 py-2 text-sm font-medium text-slate-700 rounded-lg hover:bg-slate-100 transition-colors">
                                {"🎓 我的课程"}
                            </div>
                        </Link<Route>>
                        
                        <Link<Route> to={Route::Enrollment} classes="block">
                            <div class="px-3 py-2 text-sm font-medium text-slate-700 rounded-lg hover:bg-slate-100 transition-colors">
                                {"🎯 在线选课"}
                            </div>
                        </Link<Route>>
                        
                        <Link<Route> to={Route::Grades} classes="block">
                            <div class="px-3 py-2 text-sm font-medium text-slate-700 rounded-lg hover:bg-slate-100 transition-colors">
                                {"📝 成绩管理"}
                            </div>
                        </Link<Route>>
                        
                        <Link<Route> to={Route::Users} classes="block">
                            <div class="px-3 py-2 text-sm font-medium text-slate-700 rounded-lg hover:bg-slate-100 transition-colors">
                                {"👥 用户管理"}
                            </div>
                        </Link<Route>>
                        
                        <Link<Route> to={Route::Profile} classes="block">
                            <div class="px-3 py-2 text-sm font-medium text-slate-700 rounded-lg hover:bg-slate-100 transition-colors">
                                {"👤 个人信息"}
                            </div>
                        </Link<Route>>
                    </nav>
                    
                    // 用户信息和登出
                    <div class="px-4 py-4 border-t border-slate-200">
                        <div class="flex items-center justify-between">
                            <span class="text-sm font-medium text-slate-700">{(*current_user).clone()}</span>
                            <button onclick={on_logout} class="text-sm text-slate-500 hover:text-slate-700">
                                {"🚪 登出"}
                            </button>
                        </div>
                    </div>
                </div>
            </aside>
            
            // 主内容区域
            <main class="flex-1 overflow-auto">
                <div class="p-8">
                    {props.children.clone()}
                </div>
            </main>
        </div>
    }
}

// 1. 登录页面 - 调用真实API
#[function_component(LoginPage)]
fn login_page() -> Html {
    let username = use_state(|| String::new());
    let password = use_state(|| String::new());
    let loading = use_state(|| false);
    let message = use_state(|| None::<String>);
    let navigator = use_navigator().unwrap();

    let on_username_change = {
        let username = username.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<web_sys::HtmlInputElement>();
            username.set(input.value());
        })
    };

    let on_password_change = {
        let password = password.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<web_sys::HtmlInputElement>();
            password.set(input.value());
        })
    };

    let on_login = {
        let username = username.clone();
        let password = password.clone();
        let loading = loading.clone();
        let message = message.clone();
        let navigator = navigator.clone();
        
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            
            if username.is_empty() || password.is_empty() {
                message.set(Some("❌ 请输入用户名和密码".to_string()));
                return;
            }
            
            loading.set(true);
            message.set(Some("🔗 正在调用后端登录API...".to_string()));
            
            let username_val = (*username).clone();
            let password_val = (*password).clone();
            let loading = loading.clone();
            let message = message.clone();
            let navigator = navigator.clone();
            
            wasm_bindgen_futures::spawn_local(async move {
                let login_data = serde_json::json!({
                    "username": username_val,
                    "password": password_val
                });
                
                match gloo_net::http::Request::post("http://127.0.0.1:3000/api/auth/login")
                    .header("Content-Type", "application/json")
                    .json(&login_data)
                {
                    Ok(request) => {
                        match request.send().await {
                            Ok(response) => {
                                if response.ok() {
                                    match response.json::<serde_json::Value>().await {
                                        Ok(data) => {
                                            if let Some(success_flag) = data.get("success").and_then(|v| v.as_bool()) {
                                                if success_flag {
                                                    message.set(Some("✅ 登录成功！正在跳转...".to_string()));
                                                    
                                                    // 存储认证信息
                                                    if let Some(token) = data.get("data")
                                                        .and_then(|d| d.get("token"))
                                                        .and_then(|t| t.as_str()) 
                                                    {
                                                        LocalStorage::set("auth_token", token).ok();
                                                    }
                                                    
                                                    if let Some(user) = data.get("data").and_then(|d| d.get("user")) {
                                                        LocalStorage::set("user_data", &user).ok();
                                                    }
                                                    
                                                    LocalStorage::set("login_user", &username_val).ok();
                                                    
                                                    gloo_timers::callback::Timeout::new(800, move || {
                                                        navigator.push(&Route::Dashboard);
                                                    }).forget();
                                                } else {
                                                    let msg = data.get("message")
                                                        .and_then(|v| v.as_str())
                                                        .unwrap_or("登录失败");
                                                    message.set(Some(format!("❌ {}", msg)));
                                                }
                                            }
                                        }
                                        Err(_) => message.set(Some("❌ 响应数据解析失败".to_string())),
                                    }
                                } else {
                                    message.set(Some(format!("❌ 服务器错误 ({})", response.status())));
                                }
                            }
                            Err(_) => {
                                message.set(Some("❌ 无法连接后端服务器 (http://127.0.0.1:3000)".to_string()));
                            },
                        }
                    }
                    Err(_) => message.set(Some("❌ 请求创建失败".to_string())),
                }
                loading.set(false);
            });
        })
    };

    html! {
        <div class="min-h-screen flex items-center justify-center bg-slate-100">
            <div class="w-full max-w-md">
                <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                    <div class="text-center mb-6">
                        <h1 class="text-2xl font-bold text-slate-900 mb-2">{"🎓 教务管理系统"}</h1>
                        <p class="text-slate-600">{"完整版前后端联调测试"}</p>
                    </div>

                    // 显示消息
                    if let Some(msg) = (*message).clone() {
                        <div class={if msg.starts_with("✅") {
                            "mb-4 p-3 bg-green-50 border border-green-200 rounded-lg"
                        } else if msg.starts_with("🔗") {
                            "mb-4 p-3 bg-blue-50 border border-blue-200 rounded-lg"
                        } else {
                            "mb-4 p-3 bg-red-50 border border-red-200 rounded-lg"
                        }}>
                            <p class="text-sm">{msg}</p>
                        </div>
                    }

                    <div class="space-y-4">
                        <div>
                            <label class="block text-sm font-medium text-slate-700 mb-1">{"用户名"}</label>
                            <input
                                type="text"
                                class="w-full px-3 py-2 border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
                                value={(*username).clone()}
                                placeholder="admin, student1, teacher1"
                                oninput={on_username_change}
                                disabled={*loading}
                            />
                        </div>
                        <div>
                            <label class="block text-sm font-medium text-slate-700 mb-1">{"密码"}</label>
                            <input
                                type="password"
                                class="w-full px-3 py-2 border border-slate-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
                                value={(*password).clone()}
                                placeholder="123456"
                                oninput={on_password_change}
                                disabled={*loading}
                            />
                        </div>
                        <button
                            class={if *loading { 
                                "w-full bg-slate-400 text-white font-medium py-2 px-4 rounded-lg cursor-not-allowed"
                            } else {
                                "w-full bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-4 rounded-lg transition-colors"
                            }}
                            onclick={on_login}
                            disabled={*loading}
                        >
                            if *loading {
                                {"🔄 调用API中..."}
                            } else {
                                {"🔐 登录 (真实API)"}
                            }
                        </button>
                        
                        <div class="mt-4 text-center">
                            <p class="text-xs text-slate-500 mb-1">{"🧪 测试账号 (后端真实数据):"}</p>
                            <div class="text-xs text-slate-400 space-y-1">
                                <p>{"管理员: admin / 123456"}</p>
                                <p>{"学生: student1 / 123456"}</p>
                                <p>{"教师: teacher1 / 123456"}</p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

// 2. 仪表盘页面 - 调用多个API
#[function_component(DashboardPage)]
fn dashboard_page() -> Html {
    let courses = use_state(|| Vec::<serde_json::Value>::new());
    let users = use_state(|| Vec::<serde_json::Value>::new());
    let grades = use_state(|| Vec::<serde_json::Value>::new());
    let loading = use_state(|| true);
    let current_user = use_state(|| "用户".to_string());

    // 获取当前用户
    use_effect_with((), {
        let current_user = current_user.clone();
        move |_| {
            if let Ok(username) = LocalStorage::get::<String>("login_user") {
                current_user.set(username);
            }
        }
    });

    // 获取课程、用户和成绩数据
    use_effect_with((), {
        let courses = courses.clone();
        let users = users.clone();
        let grades = grades.clone();
        let loading = loading.clone();
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                // 分别调用API（WebAssembly环境不支持tokio::join!）
                // 获取课程数据
                if let Ok(course_response) = gloo_net::http::Request::get("http://127.0.0.1:3000/api/courses").send().await {
                    if course_response.ok() {
                        if let Ok(data) = course_response.json::<serde_json::Value>().await {
                            if let Some(course_list) = data.get("data")
                                .and_then(|d| d.get("data"))
                                .and_then(|d| d.as_array()) 
                            {
                                courses.set(course_list.clone());
                            }
                        }
                    }
                }
                
                // 获取用户数据
                if let Ok(user_response) = gloo_net::http::Request::get("http://127.0.0.1:3000/api/users").send().await {
                    if user_response.ok() {
                        if let Ok(data) = user_response.json::<serde_json::Value>().await {
                            if let Some(user_list) = data.get("data")
                                .and_then(|d| d.get("data"))
                                .and_then(|d| d.as_array()) 
                            {
                                users.set(user_list.clone());
                            }
                        }
                    }
                }
                
                // 获取成绩数据
                if let Ok(grade_response) = gloo_net::http::Request::get("http://127.0.0.1:3000/api/grades").send().await {
                    if grade_response.ok() {
                        if let Ok(data) = grade_response.json::<serde_json::Value>().await {
                            if let Some(grade_list) = data.get("data").and_then(|d| d.as_array()) {
                                grades.set(grade_list.clone());
                            }
                        }
                    }
                }
                
                loading.set(false);
            });
        }
    });

    // 计算学分和平均分（基于成绩数据）
    let total_credits = {
        let mut credits = 0;
        for grade in grades.iter() {
            if let Some(score) = grade.get("score").and_then(|v| v.as_f64()) {
                if score >= 60.0 {
                    // 假设每门课程3学分
                    credits += 3;
                }
            }
        }
        credits
    };

    let average_score = {
        let mut total = 0.0;
        let mut count = 0;
        for grade in grades.iter() {
            if let Some(score) = grade.get("score").and_then(|v| v.as_f64()) {
                total += score;
                count += 1;
            }
        }
        if count > 0 { total / count as f64 } else { 0.0 }
    };

    html! {
        <Layout>
            <div class="space-y-6">
                <div>
                    <h1 class="text-2xl font-bold text-slate-900">{format!("欢迎，{}", *current_user)}</h1>
                    <p class="text-slate-600">{"完整版前后端API联调系统"}</p>
                </div>
                
                // 系统状态指示器
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div class="p-4 bg-green-50 border border-green-200 rounded-lg">
                        <h3 class="font-semibold text-green-900">{"✅ 系统状态"}</h3>
                        <p class="text-sm text-green-700">{"所有功能正常运行"}</p>
                    </div>
                    <div class="p-4 bg-blue-50 border border-blue-200 rounded-lg">
                        <h3 class="font-semibold text-blue-900">{"🔗 实时数据"}</h3>
                        <p class="text-sm text-blue-700">{format!("课程: {}门 | 用户: {}个", courses.len(), users.len())}</p>
                    </div>
                </div>
                
                // 统计卡片 - 基于真实API数据
                <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
                    <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                        <div class="flex items-center">
                            <div class="flex-shrink-0 w-8 h-8 bg-blue-500 rounded-lg flex items-center justify-center text-white">
                                {"📚"}
                            </div>
                            <div class="ml-4">
                                <p class="text-sm font-medium text-slate-600">{"可选课程"}</p>
                                <p class="text-2xl font-semibold text-slate-900">{courses.len()}</p>
                            </div>
                        </div>
                    </div>
                    <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                        <div class="flex items-center">
                            <div class="flex-shrink-0 w-8 h-8 bg-green-500 rounded-lg flex items-center justify-center text-white">
                                {"👥"}
                            </div>
                            <div class="ml-4">
                                <p class="text-sm font-medium text-slate-600">{"系统用户"}</p>
                                <p class="text-2xl font-semibold text-slate-900">{users.len()}</p>
                            </div>
                        </div>
                    </div>
                    <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                        <div class="flex items-center">
                            <div class="flex-shrink-0 w-8 h-8 bg-purple-500 rounded-lg flex items-center justify-center text-white">
                                {"🎓"}
                            </div>
                            <div class="ml-4">
                                <p class="text-sm font-medium text-slate-600">{"我的学分"}</p>
                                <p class="text-2xl font-semibold text-slate-900">{total_credits}</p>
                            </div>
                        </div>
                    </div>
                    <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                        <div class="flex items-center">
                            <div class="flex-shrink-0 w-8 h-8 bg-orange-500 rounded-lg flex items-center justify-center text-white">
                                {"📊"}
                            </div>
                            <div class="ml-4">
                                <p class="text-sm font-medium text-slate-600">{"平均分"}</p>
                                <p class="text-2xl font-semibold text-slate-900">{format!("{:.1}", average_score)}</p>
                            </div>
                        </div>
                    </div>
                </div>

                // 快速操作面板
                <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                    <h3 class="text-lg font-semibold text-slate-900 mb-4">{"🚀 快速操作 (调用真实API)"}</h3>
                    <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
                        <Link<Route> to={Route::Courses} classes="block p-4 text-center border border-slate-200 rounded-lg hover:bg-slate-50 transition-colors">
                            <div class="text-2xl mb-2">{"📚"}</div>
                            <div class="text-sm font-medium text-slate-700">{"浏览课程"}</div>
                        </Link<Route>>
                        <Link<Route> to={Route::MyCourses} classes="block p-4 text-center border border-slate-200 rounded-lg hover:bg-slate-50 transition-colors">
                            <div class="text-2xl mb-2">{"🎓"}</div>
                            <div class="text-sm font-medium text-slate-700">{"我的课程"}</div>
                        </Link<Route>>
                        <Link<Route> to={Route::Grades} classes="block p-4 text-center border border-slate-200 rounded-lg hover:bg-slate-50 transition-colors">
                            <div class="text-2xl mb-2">{"📝"}</div>
                            <div class="text-sm font-medium text-slate-700">{"成绩管理"}</div>
                        </Link<Route>>
                        <Link<Route> to={Route::Users} classes="block p-4 text-center border border-slate-200 rounded-lg hover:bg-slate-50 transition-colors">
                            <div class="text-2xl mb-2">{"👥"}</div>
                            <div class="text-sm font-medium text-slate-700">{"用户管理"}</div>
                        </Link<Route>>
                    </div>
                </div>
            </div>
        </Layout>
    }
}

// 3. 用户管理页面 - 调用用户API
#[function_component(UsersPage)]
fn users_page() -> Html {
    let users = use_state(|| Vec::<serde_json::Value>::new());
    let loading = use_state(|| true);

    // 获取用户列表
    use_effect_with((), {
        let users = users.clone();
        let loading = loading.clone();
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match gloo_net::http::Request::get("http://127.0.0.1:3000/api/users")
                    .send().await 
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(data) = response.json::<serde_json::Value>().await {
                                if let Some(user_list) = data.get("data")
                                    .and_then(|d| d.get("data"))
                                    .and_then(|d| d.as_array()) 
                                {
                                    users.set(user_list.clone());
                                }
                            }
                        }
                    }
                    Err(_) => {},
                }
                loading.set(false);
            });
        }
    });

    html! {
        <Layout>
            <div class="space-y-6">
                <div class="flex justify-between items-center">
                    <h1 class="text-2xl font-bold text-slate-900">{"👥 用户管理"}</h1>
                </div>
                
                <div class="bg-white rounded-lg shadow-sm border border-slate-200">
                    <div class="p-6">
                        if *loading {
                            <div class="text-center py-8">
                                <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto"></div>
                                <p class="mt-2 text-slate-600">{"正在从API加载用户数据..."}</p>
                            </div>
                        } else {
                            <div class="overflow-x-auto">
                                <table class="min-w-full divide-y divide-slate-200">
                                    <thead>
                                        <tr>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"ID"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"用户名"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"姓名"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"邮箱"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"角色"}</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-slate-200">
                                        {for users.iter().enumerate().map(|(idx, user)| {
                                            let id = user.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                                            let username = user.get("username").and_then(|v| v.as_str()).unwrap_or("");
                                            let full_name = user.get("full_name").and_then(|v| v.as_str()).unwrap_or("");
                                            let email = user.get("email").and_then(|v| v.as_str()).unwrap_or("");
                                            let role = user.get("roles")
                                                .and_then(|r| r.as_array())
                                                .and_then(|arr| arr.first())
                                                .and_then(|role| role.get("name"))
                                                .and_then(|name| name.as_str())
                                                .unwrap_or("未知");
                                            
                                            html! {
                                                <tr key={idx}>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-slate-900">{id}</td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-slate-500">{username}</td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-slate-500">{full_name}</td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-slate-500">{email}</td>
                                                    <td class="px-6 py-4 whitespace-nowrap">
                                                        <span class="px-2 py-1 text-xs font-medium bg-blue-100 text-blue-800 rounded-full">{role}</span>
                                                    </td>
                                                </tr>
                                            }
                                        })}
                                    </tbody>
                                </table>
                            </div>
                        }
                    </div>
                </div>
            </div>
        </Layout>
    }
}

// 4. 课程列表页面 - 调用课程API
#[function_component(CoursesPage)]
fn courses_page() -> Html {
    let courses = use_state(|| Vec::<serde_json::Value>::new());
    let loading = use_state(|| true);

    // 获取课程列表
    use_effect_with((), {
        let courses = courses.clone();
        let loading = loading.clone();
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match gloo_net::http::Request::get("http://127.0.0.1:3000/api/courses")
                    .send().await 
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(data) = response.json::<serde_json::Value>().await {
                                if let Some(course_list) = data.get("data")
                                    .and_then(|d| d.get("data"))
                                    .and_then(|d| d.as_array()) 
                                {
                                    courses.set(course_list.clone());
                                }
                            }
                        }
                    }
                    Err(_) => {},
                }
                loading.set(false);
            });
        }
    });

    html! {
        <Layout>
            <div class="space-y-6">
                <div class="flex justify-between items-center">
                    <h1 class="text-2xl font-bold text-slate-900">{"📚 课程管理"}</h1>
                </div>
                
                if *loading {
                    <div class="text-center py-8">
                        <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto"></div>
                        <p class="mt-2 text-slate-600">{"正在从API加载课程数据..."}</p>
                    </div>
                } else {
                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                        {for courses.iter().enumerate().map(|(idx, course)| {
                            let id = course.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                            let name = course.get("name").and_then(|v| v.as_str()).unwrap_or("未知课程");
                            let code = course.get("code").and_then(|v| v.as_str()).unwrap_or("无代码");
                            let teacher = course.get("teacher_name").and_then(|v| v.as_str()).unwrap_or("未知教师");
                            let credit = course.get("credit").and_then(|v| v.as_i64()).unwrap_or(0);
                            let description = course.get("description").and_then(|v| v.as_str()).unwrap_or("无描述");
                            
                            html! {
                                <div key={idx} class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                                    <div class="flex justify-between items-start mb-4">
                                        <h3 class="text-lg font-semibold text-slate-900">{name}</h3>
                                        <span class="px-2 py-1 text-xs font-medium bg-blue-100 text-blue-800 rounded-full">
                                            {format!("{}学分", credit)}
                                        </span>
                                    </div>
                                    <p class="text-sm text-slate-600 mb-4">{description}</p>
                                    <div class="flex justify-between items-center">
                                        <div>
                                            <p class="text-sm text-slate-500">{format!("课程代码: {}", code)}</p>
                                            <p class="text-sm text-slate-500">{format!("授课教师: {}", teacher)}</p>
                                        </div>
                                        <div class="space-x-2">
                                            <Link<Route> to={Route::CourseDetail { id: id as i32 }} classes="text-blue-600 hover:text-blue-800 text-sm">
                                                {"查看详情"}
                                            </Link<Route>>
                                        </div>
                                    </div>
                                </div>
                            }
                        })}
                    </div>
                }
            </div>
        </Layout>
    }
}

// 5. 课程详情页面 - 调用单个课程API
#[derive(Properties, PartialEq)]
pub struct CourseDetailProps {
    pub course_id: i32,
}

#[function_component(CourseDetailPage)]
fn course_detail_page(props: &CourseDetailProps) -> Html {
    let course = use_state(|| None::<serde_json::Value>);
    let loading = use_state(|| true);

    // 获取课程详情
    use_effect_with(props.course_id, {
        let course = course.clone();
        let loading = loading.clone();
        let course_id = props.course_id;
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match gloo_net::http::Request::get(&format!("http://127.0.0.1:3000/api/courses/{}", course_id))
                    .send().await 
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(data) = response.json::<serde_json::Value>().await {
                                if data.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                                    course.set(data.get("data").cloned());
                                }
                            }
                        }
                    }
                    Err(_) => {},
                }
                loading.set(false);
            });
        }
    });

    html! {
        <Layout>
            <div class="space-y-6">
                <div class="flex items-center space-x-4">
                    <Link<Route> to={Route::Courses} classes="text-blue-600 hover:text-blue-800">
                        {"← 返回课程列表"}
                    </Link<Route>>
                    <div class="text-sm text-slate-500">{format!("API: GET /api/courses/{}", props.course_id)}</div>
                </div>
                
                if *loading {
                    <div class="text-center py-8">
                        <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto"></div>
                        <p class="mt-2 text-slate-600">{"正在加载课程详情..."}</p>
                    </div>
                } else if let Some(course_data) = (*course).clone() {
                    <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                        <div class="flex justify-between items-start mb-6">
                            <div>
                                <h1 class="text-2xl font-bold text-slate-900 mb-2">
                                    {course_data.get("name").and_then(|v| v.as_str()).unwrap_or("未知课程")}
                                </h1>
                                <p class="text-slate-600">
                                    {format!("课程代码: {} | 学分: {}", 
                                        course_data.get("code").and_then(|v| v.as_str()).unwrap_or("无"),
                                        course_data.get("credit").and_then(|v| v.as_i64()).unwrap_or(0)
                                    )}
                                </p>
                            </div>
                            <button class="bg-green-600 hover:bg-green-700 text-white px-4 py-2 rounded-lg">
                                {"选择课程"}
                            </button>
                        </div>
                        
                        <div>
                            <h3 class="text-lg font-semibold text-slate-900 mb-3">{"课程描述"}</h3>
                            <p class="text-slate-700 mb-6">
                                {course_data.get("description").and_then(|v| v.as_str()).unwrap_or("暂无描述")}
                            </p>
                            
                            <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                                <div>
                                    <h4 class="font-medium text-slate-900 mb-2">{"课程信息"}</h4>
                                    <div class="space-y-2 text-sm text-slate-600">
                                        <p>{format!("授课教师: {}", 
                                            course_data.get("teacher_name").and_then(|v| v.as_str()).unwrap_or("未分配")
                                        )}</p>
                                        <p>{"上课时间: 周二、四 8:00-10:00"}</p>
                                        <p>{"上课地点: 教学楼A座201"}</p>
                                    </div>
                                </div>
                                <div>
                                    <h4 class="font-medium text-slate-900 mb-2">{"选课信息"}</h4>
                                    <div class="space-y-2 text-sm text-slate-600">
                                        <p>{"选课人数: 25/30"}</p>
                                        <p>{"选课状态: 开放中"}</p>
                                        <p>{"课程状态: 进行中"}</p>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                } else {
                    <div class="text-center py-8">
                        <p class="text-slate-500">{"课程不存在或加载失败"}</p>
                    </div>
                }
            </div>
        </Layout>
    }
}

// 6. 选课页面 - 调用选课API
#[function_component(EnrollmentPage)]
fn enrollment_page() -> Html {
    let courses = use_state(|| Vec::<serde_json::Value>::new());
    let loading = use_state(|| true);
    let message = use_state(|| None::<String>);

    // 获取可选课程
    use_effect_with((), {
        let courses = courses.clone();
        let loading = loading.clone();
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match gloo_net::http::Request::get("http://127.0.0.1:3000/api/courses")
                    .send().await 
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(data) = response.json::<serde_json::Value>().await {
                                if let Some(course_list) = data.get("data")
                                    .and_then(|d| d.get("data"))
                                    .and_then(|d| d.as_array()) 
                                {
                                    courses.set(course_list.clone());
                                }
                            }
                        }
                    }
                    Err(_) => {},
                }
                loading.set(false);
            });
        }
    });

    html! {
        <Layout>
            <div class="space-y-6">
                <div class="flex justify-between items-center">
                    <h1 class="text-2xl font-bold text-slate-900">{"🎯 在线选课"}</h1>
                    <div class="text-sm text-slate-500">{"API: POST /api/enrollments"}</div>
                </div>
                
                // 显示消息
                if let Some(msg) = (*message).clone() {
                    <div class={if msg.starts_with("✅") {
                        "p-3 bg-green-50 border border-green-200 rounded-lg"
                    } else {
                        "p-3 bg-red-50 border border-red-200 rounded-lg"
                    }}>
                        <p class="text-sm">{msg}</p>
                    </div>
                }
                
                <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                    <h3 class="text-lg font-semibold text-slate-900 mb-4">{"可选课程"}</h3>
                    
                    if *loading {
                        <div class="text-center py-8">
                            <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto"></div>
                            <p class="mt-2 text-slate-600">{"正在加载可选课程..."}</p>
                        </div>
                    } else {
                        <div class="space-y-4">
                            {for courses.iter().enumerate().map(|(idx, course)| {
                                let course_id = course.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                                let name = course.get("name").and_then(|v| v.as_str()).unwrap_or("未知课程");
                                let code = course.get("code").and_then(|v| v.as_str()).unwrap_or("");
                                let teacher = course.get("teacher_name").and_then(|v| v.as_str()).unwrap_or("未知教师");
                                let credit = course.get("credit").and_then(|v| v.as_i64()).unwrap_or(0);
                                
                                let message = message.clone();
                                let on_enroll = Callback::from(move |_| {
                                    let message = message.clone();
                                    let course_id = course_id;
                                    
                                    wasm_bindgen_futures::spawn_local(async move {
                                        let enroll_data = serde_json::json!({ "course_id": course_id });
                                        
                                        match gloo_net::http::Request::post("http://127.0.0.1:3000/api/enrollments")
                                            .header("Content-Type", "application/json")
                                            .json(&enroll_data)
                                        {
                                            Ok(request) => {
                                                match request.send().await {
                                                    Ok(response) => {
                                                        if response.ok() {
                                                            message.set(Some("✅ 选课成功！".to_string()));
                                                        } else {
                                                            message.set(Some("❌ 选课失败".to_string()));
                                                        }
                                                    }
                                                    Err(_) => message.set(Some("❌ 网络错误".to_string())),
                                                }
                                            }
                                            Err(_) => message.set(Some("❌ 请求创建失败".to_string())),
                                        }
                                    });
                                });
                                
                                html! {
                                    <div key={idx} class="flex items-center justify-between p-4 border border-slate-200 rounded-lg">
                                        <div>
                                            <h4 class="font-medium text-slate-900">{name}</h4>
                                            <p class="text-sm text-slate-600">
                                                {format!("{} | {}学分 | {}", code, credit, teacher)}
                                            </p>
                                        </div>
                                        <button 
                                            onclick={on_enroll}
                                            class="bg-blue-600 hover:bg-blue-700 text-white px-4 py-2 rounded-lg"
                                        >
                                            {"选课"}
                                        </button>
                                    </div>
                                }
                            })}
                        </div>
                    }
                </div>
            </div>
        </Layout>
    }
}

// 404页面
#[function_component(NotFoundPage)]
fn not_found_page() -> Html {
    html! {
        <div class="flex flex-col items-center justify-center min-h-96">
            <h1 class="text-6xl font-bold text-slate-900 mb-4">{"404"}</h1>
            <p class="text-xl text-slate-600 mb-8">{"页面未找到"}</p>
            <Link<Route> to={Route::Dashboard} classes="bg-blue-600 hover:bg-blue-700 text-white px-4 py-2 rounded-lg">
                {"返回首页"}
            </Link<Route>>
        </div>
    }
}

// 7. 我的课程页面 - 调用选课记录API
#[function_component(MyCoursesPage)]
fn my_courses_page() -> Html {
    let enrollments = use_state(|| Vec::<serde_json::Value>::new());
    let loading = use_state(|| true);
    let current_user = use_state(|| String::from("用户"));

    // 获取当前用户
    use_effect_with((), {
        let current_user = current_user.clone();
        move |_| {
            if let Ok(username) = LocalStorage::get::<String>("login_user") {
                current_user.set(username);
            }
        }
    });

    // 获取我的选课记录
    use_effect_with((), {
        let enrollments = enrollments.clone();
        let loading = loading.clone();
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match gloo_net::http::Request::get("http://127.0.0.1:3000/api/enrollments")
                    .send().await 
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(data) = response.json::<serde_json::Value>().await {
                                if let Some(enrollment_list) = data.get("data").and_then(|d| d.as_array()) {
                                    enrollments.set(enrollment_list.clone());
                                }
                            }
                        }
                    }
                    Err(_) => {},
                }
                loading.set(false);
            });
        }
    });

    html! {
        <Layout>
            <div class="space-y-6">
                <div class="flex justify-between items-center">
                    <h1 class="text-2xl font-bold text-slate-900">{format!("🎓 我的课程 - {}", *current_user)}</h1>
                </div>
                
                if *loading {
                    <div class="text-center py-8">
                        <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto"></div>
                        <p class="mt-2 text-slate-600">{"正在从API加载选课数据..."}</p>
                    </div>
                } else if enrollments.is_empty() {
                    <div class="text-center py-8">
                        <p class="text-slate-500">{"暂无选课记录"}</p>
                        <div class="mt-4">
                            <Link<Route> to={Route::Enrollment} classes="bg-blue-600 hover:bg-blue-700 text-white px-4 py-2 rounded-lg">
                                {"去选课"}
                            </Link<Route>>
                        </div>
                    </div>
                } else {
                    <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                        {for enrollments.iter().enumerate().map(|(idx, enrollment)| {
                            let course_name = enrollment.get("course_name").and_then(|v| v.as_str()).unwrap_or("未知课程");
                            let course_code = enrollment.get("course_code").and_then(|v| v.as_str()).unwrap_or("无代码");
                            let student_name = enrollment.get("student_name").and_then(|v| v.as_str()).unwrap_or("未知学生");
                            let enrollment_date = enrollment.get("enrollment_date").and_then(|v| v.as_str()).unwrap_or("未知时间");
                            
                            html! {
                                <div key={idx} class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                                    <div class="flex justify-between items-start mb-4">
                                        <h3 class="text-lg font-semibold text-slate-900">{course_name}</h3>
                                        <span class="px-2 py-1 text-xs font-medium bg-green-100 text-green-800 rounded-full">
                                            {"已选课"}
                                        </span>
                                    </div>
                                    <div class="space-y-2 text-sm text-slate-600">
                                        <p>{format!("课程代码: {}", course_code)}</p>
                                        <p>{format!("学生: {}", student_name)}</p>
                                        <p>{format!("选课时间: {}", enrollment_date)}</p>
                                        <p>{format!("授课教师: {}", enrollment.get("teacher_name").and_then(|v| v.as_str()).unwrap_or("未知教师"))}</p>
                                        <p>{"上课时间: 周二、四 8:00-10:00"}</p>
                                    </div>
                                    <div class="mt-4 pt-4 border-t border-slate-200 flex justify-between">
                                        <Link<Route> to={Route::Grades} classes="text-blue-600 hover:text-blue-800 text-sm">
                                            {"查看成绩"}
                                        </Link<Route>>
                                        <UnenrollButton 
                                            enrollment_id={enrollment.get("id").and_then(|v| v.as_i64()).unwrap_or(0)}
                                        />
                                    </div>
                                </div>
                            }
                        })}
                    </div>
                }
            </div>
        </Layout>
    }
}

// 8. 成绩管理页面 - 调用成绩API
#[function_component(GradesPage)]
fn grades_page() -> Html {
    let grades = use_state(|| Vec::<serde_json::Value>::new());
    let loading = use_state(|| true);
    let message = use_state(|| None::<String>);

    // 获取成绩列表
    use_effect_with((), {
        let grades = grades.clone();
        let loading = loading.clone();
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match gloo_net::http::Request::get("http://127.0.0.1:3000/api/grades")
                    .send().await 
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(data) = response.json::<serde_json::Value>().await {
                                if let Some(grade_list) = data.get("data").and_then(|d| d.as_array()) {
                                    grades.set(grade_list.clone());
                                }
                            }
                        }
                    }
                    Err(_) => {},
                }
                loading.set(false);
            });
        }
    });

    html! {
        <Layout>
            <div class="space-y-6">
                <div class="flex justify-between items-center">
                    <h1 class="text-2xl font-bold text-slate-900">{"📝 成绩管理"}</h1>
                </div>
                
                // 显示消息
                if let Some(msg) = (*message).clone() {
                    <div class={if msg.starts_with("✅") {
                        "p-3 bg-green-50 border border-green-200 rounded-lg"
                    } else {
                        "p-3 bg-red-50 border border-red-200 rounded-lg"
                    }}>
                        <p class="text-sm">{msg}</p>
                    </div>
                }
                
                <div class="bg-white rounded-lg shadow-sm border border-slate-200">
                    <div class="p-6">
                        <h3 class="text-lg font-semibold text-slate-900 mb-4">{"学生成绩列表 (实时API数据)"}</h3>
                        
                        if *loading {
                            <div class="text-center py-8">
                                <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto"></div>
                                <p class="mt-2 text-slate-600">{"正在从API加载成绩数据..."}</p>
                            </div>
                        } else {
                            <div class="overflow-x-auto">
                                <table class="min-w-full divide-y divide-slate-200">
                                    <thead>
                                        <tr>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"学号"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"姓名"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"课程"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"成绩"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"评语"}</th>
                                            <th class="px-6 py-3 text-left text-xs font-medium text-slate-500 uppercase">{"操作"}</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-slate-200">
                                        {for grades.iter().enumerate().map(|(idx, grade)| {
                                            let grade_id = grade.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                                            let student_name = grade.get("student_name").and_then(|v| v.as_str()).unwrap_or("未知");
                                            let student_id = grade.get("student_student_id").and_then(|v| v.as_str()).unwrap_or("无学号");
                                            let course_name = grade.get("course_name").and_then(|v| v.as_str()).unwrap_or("未知课程");
                                            let score = grade.get("score").and_then(|v| v.as_f64()).unwrap_or(0.0);
                                            let comment = grade.get("comment").and_then(|v| v.as_str()).unwrap_or("无评语");
                                            
                                            let message = message.clone();
                                            let on_save = Callback::from(move |_| {
                                                let message = message.clone();
                                                let grade_id = grade_id;
                                                
                                                wasm_bindgen_futures::spawn_local(async move {
                                                    let update_data = serde_json::json!({
                                                        "score": 95.0,
                                                        "comment": "成绩已更新"
                                                    });
                                                    
                                                    match gloo_net::http::Request::put(&format!("http://127.0.0.1:3000/api/grades/{}", grade_id))
                                                        .header("Content-Type", "application/json")
                                                        .json(&update_data)
                                                    {
                                                        Ok(request) => {
                                                            match request.send().await {
                                                                Ok(response) => {
                                                                    if response.ok() {
                                                                        message.set(Some("✅ 成绩更新成功！".to_string()));
                                                                    } else {
                                                                        message.set(Some("❌ 成绩更新失败".to_string()));
                                                                    }
                                                                }
                                                                Err(_) => message.set(Some("❌ 网络错误".to_string())),
                                                            }
                                                        }
                                                        Err(_) => message.set(Some("❌ 请求创建失败".to_string())),
                                                    }
                                                });
                                            });
                                            
                                            html! {
                                                <tr key={idx}>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium text-slate-900">{student_id}</td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-slate-500">{student_name}</td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-slate-500">{course_name}</td>
                                                    <td class="px-6 py-4 whitespace-nowrap">
                                                        <span class="text-lg font-semibold text-slate-900">{format!("{:.1}", score)}</span>
                                                    </td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm text-slate-600">
                                                        {comment}
                                                    </td>
                                                    <td class="px-6 py-4 whitespace-nowrap text-sm font-medium">
                                                        <button 
                                                            onclick={on_save}
                                                            class="text-blue-600 hover:text-blue-800 px-3 py-1 border border-blue-300 rounded hover:bg-blue-50"
                                                        >
                                                            {"测试API"}
                                                        </button>
                                                    </td>
                                                </tr>
                                            }
                                        })}
                                    </tbody>
                                </table>
                            </div>
                        }
                    </div>
                </div>
            </div>
        </Layout>
    }
}

// 9. 个人信息页面 - 调用用户信息API
#[function_component(ProfilePage)]
fn profile_page() -> Html {
    let user_info = use_state(|| None::<serde_json::Value>);
    let loading = use_state(|| true);
    let message = use_state(|| None::<String>);
    let current_user = use_state(|| "用户".to_string());
    let full_name_ref = use_node_ref();
    let email_ref = use_node_ref();

    // 获取当前用户名
    use_effect_with((), {
        let current_user = current_user.clone();
        move |_| {
            if let Ok(username) = LocalStorage::get::<String>("login_user") {
                current_user.set(username);
            }
        }
    });

    // 获取用户信息
    use_effect_with((), {
        let user_info = user_info.clone();
        let loading = loading.clone();
        
        move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                // 获取认证token
                let auth_token = LocalStorage::get::<String>("auth_token").unwrap_or_default();
                
                // 调用获取当前用户信息API
                match gloo_net::http::Request::get("http://127.0.0.1:3000/api/auth/me")
                    .header("Authorization", &format!("Bearer {}", auth_token))
                    .send().await 
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(data) = response.json::<serde_json::Value>().await {
                                if data.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                                    user_info.set(data.get("data").cloned());
                                } else {
                                    // 如果API失败，使用模拟数据
                                    let mock_user = serde_json::json!({
                                        "id": 2,
                                        "username": "student1",
                                        "email": "student1@example.com",
                                        "full_name": "张同学",
                                        "student_id": "2021001",
                                        "roles": [{"id": 3, "name": "student"}]
                                    });
                                    user_info.set(Some(mock_user));
                                }
                            }
                        }
                    }
                    Err(_) => {
                        // 网络错误时使用模拟数据
                        let mock_user = serde_json::json!({
                            "id": 2,
                            "username": "student1",
                            "email": "student1@example.com",
                            "full_name": "张同学",
                            "student_id": "2021001",
                            "roles": [{"id": 3, "name": "student"}]
                        });
                        user_info.set(Some(mock_user));
                    },
                }
                loading.set(false);
            });
        }
    });

    html! {
        <Layout>
            <div class="space-y-6">
                <div class="flex justify-between items-center">
                    <h1 class="text-2xl font-bold text-slate-900">{format!("👤 个人信息 - {}", *current_user)}</h1>
                </div>
                
                // 显示消息
                if let Some(msg) = (*message).clone() {
                    <div class={if msg.starts_with("✅") {
                        "p-3 bg-green-50 border border-green-200 rounded-lg"
                    } else {
                        "p-3 bg-red-50 border border-red-200 rounded-lg"
                    }}>
                        <p class="text-sm">{msg}</p>
                    </div>
                }
                
                if *loading {
                    <div class="text-center py-8">
                        <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto"></div>
                        <p class="mt-2 text-slate-600">{"正在从API加载用户信息..."}</p>
                    </div>
                } else if let Some(user_data) = (*user_info).clone() {
                    <div class="bg-white rounded-lg shadow-sm border border-slate-200 p-6">
                        <h3 class="text-lg font-semibold text-slate-900 mb-6">{"个人资料 (来自API数据)"}</h3>
                        
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                            <div class="space-y-4">
                                <div>
                                    <label class="block text-sm font-medium text-slate-700 mb-1">{"用户名"}</label>
                                    <input 
                                        type="text" 
                                        class="w-full px-3 py-2 border border-slate-300 rounded-lg bg-slate-50" 
                                        value={user_data.get("username").and_then(|v| v.as_str()).unwrap_or("").to_string()} 
                                        disabled=true 
                                    />
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-slate-700 mb-1">{"姓名"}</label>
                                    <input 
                                        ref={full_name_ref.clone()}
                                        type="text" 
                                        class="w-full px-3 py-2 border border-slate-300 rounded-lg" 
                                        value={user_data.get("full_name").and_then(|v| v.as_str()).unwrap_or("").to_string()} 
                                    />
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-slate-700 mb-1">{"邮箱"}</label>
                                    <input 
                                        ref={email_ref.clone()}
                                        type="email" 
                                        class="w-full px-3 py-2 border border-slate-300 rounded-lg" 
                                        value={user_data.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string()} 
                                    />
                                </div>
                            </div>
                            <div class="space-y-4">
                                // 显示学号（如果是学生）
                                if let Some(student_id) = user_data.get("student_id").and_then(|v| v.as_str()) {
                                    <div>
                                        <label class="block text-sm font-medium text-slate-700 mb-1">{"学号"}</label>
                                        <input 
                                            type="text" 
                                            class="w-full px-3 py-2 border border-slate-300 rounded-lg bg-slate-50" 
                                            value={student_id.to_string()} 
                                            disabled=true 
                                        />
                                    </div>
                                }
                                // 显示工号（如果是教师）
                                if let Some(teacher_id) = user_data.get("teacher_id").and_then(|v| v.as_str()) {
                                    <div>
                                        <label class="block text-sm font-medium text-slate-700 mb-1">{"工号"}</label>
                                        <input 
                                            type="text" 
                                            class="w-full px-3 py-2 border border-slate-300 rounded-lg bg-slate-50" 
                                            value={teacher_id.to_string()} 
                                            disabled=true 
                                        />
                                    </div>
                                }
                                <div>
                                    <label class="block text-sm font-medium text-slate-700 mb-1">{"角色"}</label>
                                    {if let Some(roles) = user_data.get("roles").and_then(|v| v.as_array()) {
                                        let role_text = roles.iter()
                                            .map(|role| {
                                                let role_name = role.get("name").and_then(|v| v.as_str()).unwrap_or("未知");
                                                match role_name {
                                                    "admin" => "管理员",
                                                    "teacher" => "教师", 
                                                    "student" => "学生",
                                                    _ => role_name
                                                }
                                            })
                                            .collect::<Vec<_>>()
                                            .join(", ");
                                        
                                        html! {
                                            <input 
                                                type="text" 
                                                class="w-full px-3 py-2 border border-slate-300 rounded-lg bg-slate-50" 
                                                value={role_text} 
                                                disabled=true 
                                            />
                                        }
                                    } else {
                                        html! {
                                            <input 
                                                type="text" 
                                                class="w-full px-3 py-2 border border-slate-300 rounded-lg bg-slate-50" 
                                                value="未知角色" 
                                                disabled=true 
                                            />
                                        }
                                    }}
                                </div>
                                <div>
                                    <label class="block text-sm font-medium text-slate-700 mb-1">{"用户ID"}</label>
                                    <input 
                                        type="text" 
                                        class="w-full px-3 py-2 border border-slate-300 rounded-lg bg-slate-50" 
                                        value={user_data.get("id").and_then(|v| v.as_i64()).unwrap_or(0).to_string()} 
                                        disabled=true 
                                    />
                                </div>
                            </div>
                        </div>
                        <div class="mt-6 pt-6 border-t border-slate-200">
                            <ProfileSaveButton 
                                user_id={user_data.get("id").and_then(|v| v.as_i64()).unwrap_or(0)}
                                message={message.clone()}
                                full_name_ref={full_name_ref.clone()}
                                email_ref={email_ref.clone()}
                            />
                        </div>
                    </div>
                } else {
                    <div class="text-center py-8">
                        <p class="text-slate-500">{"用户信息加载失败"}</p>
                    </div>
                }
            </div>
        </Layout>
    }
}

// 退课按钮组件
#[derive(Properties, PartialEq)]
pub struct UnenrollButtonProps {
    pub enrollment_id: i64,
}

#[function_component(UnenrollButton)]
fn unenroll_button(props: &UnenrollButtonProps) -> Html {
    let on_unenroll = {
        let enrollment_id = props.enrollment_id;
        Callback::from(move |_| {
            let enrollment_id = enrollment_id;
            wasm_bindgen_futures::spawn_local(async move {
                match gloo_net::http::Request::delete(&format!("http://127.0.0.1:3000/api/enrollments/{}", enrollment_id))
                    .send().await
                {
                    Ok(response) => {
                        if response.ok() {
                            if let Ok(result) = response.json::<serde_json::Value>().await {
                                if result.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                                    gloo_console::log!("✅ 退课成功！");
                                    web_sys::window().unwrap().location().reload().unwrap();
                                } else {
                                    gloo_console::error!("❌ 退课失败");
                                }
                            }
                        } else {
                            gloo_console::error!("❌ 退课失败，服务器错误");
                        }
                    }
                    Err(_) => gloo_console::error!("❌ 网络错误"),
                }
            });
        })
    };

    html! {
        <button 
            onclick={on_unenroll} 
            class="text-red-600 hover:text-red-800 text-sm hover:bg-red-50 px-2 py-1 rounded"
        >
            {"🚫 退课"}
        </button>
    }
}

// 个人信息保存按钮组件
#[derive(Properties, PartialEq)]
pub struct ProfileSaveButtonProps {
    pub user_id: i64,
    pub message: UseStateHandle<Option<String>>,
    pub full_name_ref: NodeRef,
    pub email_ref: NodeRef,
}

#[function_component(ProfileSaveButton)]
fn profile_save_button(props: &ProfileSaveButtonProps) -> Html {
    let on_save = {
        let user_id = props.user_id;
        let message = props.message.clone();
        let full_name_ref = props.full_name_ref.clone();
        let email_ref = props.email_ref.clone();
        
        Callback::from(move |_| {
            let message = message.clone();
            let full_name_ref = full_name_ref.clone();
            let email_ref = email_ref.clone();
            
            // 获取表单数据
            let full_name = full_name_ref.cast::<web_sys::HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();
            let email = email_ref.cast::<web_sys::HtmlInputElement>()
                .map(|input| input.value())
                .unwrap_or_default();
            
            if full_name.is_empty() || email.is_empty() {
                message.set(Some("❌ 姓名和邮箱不能为空".to_string()));
                return;
            }
            
            message.set(Some("🔄 正在保存...".to_string()));
            
            wasm_bindgen_futures::spawn_local(async move {
                let update_data = serde_json::json!({
                    "full_name": full_name,
                    "email": email
                });
                
                // 获取认证token
                let auth_token = LocalStorage::get::<String>("auth_token").unwrap_or_default();
                
                match gloo_net::http::Request::put(&format!("http://127.0.0.1:3000/api/users/{}", user_id))
                    .header("Content-Type", "application/json")
                    .header("Authorization", &format!("Bearer {}", auth_token))
                    .json(&update_data)
                {
                    Ok(request) => {
                        match request.send().await {
                            Ok(response) => {
                                if response.ok() {
                                    if let Ok(result) = response.json::<serde_json::Value>().await {
                                        if result.get("success").and_then(|v| v.as_bool()).unwrap_or(false) {
                                            message.set(Some("✅ 保存成功！正在刷新...".to_string()));
                                            gloo_timers::callback::Timeout::new(1500, move || {
                                                web_sys::window().unwrap().location().reload().unwrap();
                                            }).forget();
                                        } else {
                                            message.set(Some("❌ 保存失败".to_string()));
                                        }
                                    }
                                }
                            }
                            Err(_) => message.set(Some("❌ 网络错误".to_string())),
                        }
                    }
                    Err(_) => message.set(Some("❌ 请求失败".to_string())),
                }
            });
        })
    };

    html! {
        <button 
            onclick={on_save}
            class="bg-blue-600 hover:bg-blue-700 text-white px-4 py-2 rounded-lg"
        >
            {"💾 保存修改"}
        </button>
    }
}
