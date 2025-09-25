use anyhow::Result;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Json,
    routing::{get, post, put},
    Router,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{DateTime, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{sqlite::{SqlitePoolOptions, SqliteConnectOptions}, Row, SqlitePool};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

// 应用状态
#[derive(Clone)]
struct AppState {
    db: SqlitePool,
    jwt_secret: String,
}

// 数据模型
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
struct User {
    id: i64,
    username: String,
    email: String,
    full_name: String,
    student_id: Option<String>,
    teacher_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
struct UserWithPassword {
    id: i64,
    username: String,
    password_hash: String,
    email: String,
    full_name: String,
    student_id: Option<String>,
    teacher_id: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
struct Role {
    id: i64,
    name: String,
    description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
struct Course {
    id: i64,
    code: String,
    name: String,
    description: Option<String>,
    credit: i64,
    teacher_id: Option<i64>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
struct Enrollment {
    id: i64,
    student_id: i64,
    course_id: i64,
    enrollment_date: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
struct Grade {
    id: i64,
    enrollment_id: i64,
    score: Option<f64>,
    comment: Option<String>,
    updated_by: Option<i64>,
    updated_at: DateTime<Utc>,
}

// 请求模型
#[derive(Debug, Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct EnrollmentRequest {
    course_id: i64,
}

#[derive(Debug, Deserialize)]
struct GradeUpdateRequest {
    score: Option<f64>,
    comment: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GradeCreateRequest {
    enrollment_id: i64,
    score: Option<f64>,
    comment: Option<String>,
    updated_by: Option<i64>,
}

// JWT Claims
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String, // 用户ID
    username: String,
    exp: usize, // 过期时间
}

// 从请求头中提取用户ID
fn extract_user_id_from_headers(headers: &HeaderMap, jwt_secret: &str) -> Result<i64, StatusCode> {
    let auth_header = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    
    if !auth_header.starts_with("Bearer ") {
        return Err(StatusCode::UNAUTHORIZED);
    }
    
    let token = &auth_header[7..]; // 去掉"Bearer "前缀
    
    // 解码JWT token
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::default()
    ).map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    token_data.claims.sub.parse::<i64>().map_err(|_| StatusCode::UNAUTHORIZED)
}

// 检查用户是否是管理员
async fn check_user_is_admin(db: &SqlitePool, user_id: i64) -> Result<bool, sqlx::Error> {
    let admin_role: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM user_roles ur 
         JOIN roles r ON ur.role_id = r.id 
         WHERE ur.user_id = ? AND r.name = 'admin'"
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?;
    
    Ok(admin_role.is_some())
}

// 数据库初始化
async fn init_database(db: &SqlitePool) -> Result<()> {
    println!("📊 正在初始化数据库表结构...");

    // 创建用户表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT UNIQUE NOT NULL,
            password_hash TEXT NOT NULL,
            email TEXT UNIQUE NOT NULL,
            full_name TEXT NOT NULL,
            student_id TEXT UNIQUE,
            teacher_id TEXT UNIQUE,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(db)
    .await?;

    // 创建角色表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS roles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT UNIQUE NOT NULL,
            description TEXT
        )
        "#,
    )
    .execute(db)
    .await?;

    // 创建用户角色关联表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS user_roles (
            user_id INTEGER NOT NULL,
            role_id INTEGER NOT NULL,
            PRIMARY KEY (user_id, role_id),
            FOREIGN KEY (user_id) REFERENCES users(id),
            FOREIGN KEY (role_id) REFERENCES roles(id)
        )
        "#,
    )
    .execute(db)
    .await?;

    // 创建课程表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS courses (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            code TEXT UNIQUE NOT NULL,
            name TEXT NOT NULL,
            description TEXT,
            credit INTEGER NOT NULL,
            teacher_id INTEGER,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (teacher_id) REFERENCES users(id)
        )
        "#,
    )
    .execute(db)
    .await?;

    // 创建选课表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS enrollments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            student_id INTEGER NOT NULL,
            course_id INTEGER NOT NULL,
            enrollment_date DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            UNIQUE (student_id, course_id),
            FOREIGN KEY (student_id) REFERENCES users(id),
            FOREIGN KEY (course_id) REFERENCES courses(id)
        )
        "#,
    )
    .execute(db)
    .await?;

    // 创建成绩表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS grades (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            enrollment_id INTEGER UNIQUE NOT NULL,
            score REAL CHECK (score >= 0 AND score <= 100),
            comment TEXT,
            updated_by INTEGER,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (enrollment_id) REFERENCES enrollments(id),
            FOREIGN KEY (updated_by) REFERENCES users(id)
        )
        "#,
    )
    .execute(db)
    .await?;

    println!("✅ 数据库表结构初始化完成");
    Ok(())
}

// 插入测试数据
async fn seed_data(db: &SqlitePool) -> Result<()> {
    println!("🌱 正在插入测试数据...");

    // 检查是否已有数据
    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(db)
        .await?;

    if user_count > 0 {
        println!("📝 数据库已有数据，跳过插入");
        return Ok(());
    }

    // 插入角色数据
    sqlx::query("INSERT INTO roles (name, description) VALUES (?, ?)")
        .bind("admin")
        .bind("系统管理员")
        .execute(db)
        .await?;

    sqlx::query("INSERT INTO roles (name, description) VALUES (?, ?)")
        .bind("teacher")
        .bind("教师")
        .execute(db)
        .await?;

    sqlx::query("INSERT INTO roles (name, description) VALUES (?, ?)")
        .bind("student")
        .bind("学生")
        .execute(db)
        .await?;

    // 密码：123456 的 bcrypt 哈希值
    let password_hash = hash("123456", DEFAULT_COST)?;

    // 插入测试用户
    let admin_id = sqlx::query("INSERT INTO users (username, password_hash, email, full_name) VALUES (?, ?, ?, ?)")
        .bind("admin")
        .bind(&password_hash)
        .bind("admin@example.com")
        .bind("系统管理员")
        .execute(db)
        .await?
        .last_insert_rowid();

    let student1_id = sqlx::query("INSERT INTO users (username, password_hash, email, full_name, student_id) VALUES (?, ?, ?, ?, ?)")
        .bind("student1")
        .bind(&password_hash)
        .bind("student1@example.com")
        .bind("张同学")
        .bind("2021001")
        .execute(db)
        .await?
        .last_insert_rowid();

    let teacher1_id = sqlx::query("INSERT INTO users (username, password_hash, email, full_name, teacher_id) VALUES (?, ?, ?, ?, ?)")
        .bind("teacher1")
        .bind(&password_hash)
        .bind("teacher1@example.com")
        .bind("张教授")
        .bind("T001")
        .execute(db)
        .await?
        .last_insert_rowid();

    // 分配用户角色
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, 1)")
        .bind(admin_id)
        .execute(db)
        .await?;

    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, 3)")
        .bind(student1_id)
        .execute(db)
        .await?;

    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, 2)")
        .bind(teacher1_id)
        .execute(db)
        .await?;

    // 插入测试课程
    let course1_id = sqlx::query("INSERT INTO courses (code, name, description, credit, teacher_id) VALUES (?, ?, ?, ?, ?)")
        .bind("CS101")
        .bind("数据结构与算法")
        .bind("计算机科学核心课程，学习各种数据结构和算法的设计与分析。")
        .bind(3)
        .bind(teacher1_id)
        .execute(db)
        .await?
        .last_insert_rowid();

    let course2_id = sqlx::query("INSERT INTO courses (code, name, description, credit, teacher_id) VALUES (?, ?, ?, ?, ?)")
        .bind("CS102")
        .bind("计算机网络")
        .bind("深入理解网络协议、网络架构和网络安全等相关知识。")
        .bind(3)
        .bind(teacher1_id)
        .execute(db)
        .await?
        .last_insert_rowid();

    sqlx::query("INSERT INTO courses (code, name, description, credit, teacher_id) VALUES (?, ?, ?, ?, ?)")
        .bind("CS103")
        .bind("Web开发基础")
        .bind("学习现代Web开发技术，包括前端和后端开发。")
        .bind(2)
        .bind(teacher1_id)
        .execute(db)
        .await?;

    // 插入测试选课记录
    let enrollment1_id = sqlx::query("INSERT INTO enrollments (student_id, course_id) VALUES (?, ?)")
        .bind(student1_id)
        .bind(course1_id)
        .execute(db)
        .await?
        .last_insert_rowid();

    let enrollment2_id = sqlx::query("INSERT INTO enrollments (student_id, course_id) VALUES (?, ?)")
        .bind(student1_id)
        .bind(course2_id)
        .execute(db)
        .await?
        .last_insert_rowid();

    // 插入测试成绩
    sqlx::query("INSERT INTO grades (enrollment_id, score, comment, updated_by) VALUES (?, ?, ?, ?)")
        .bind(enrollment1_id)
        .bind(89.5)
        .bind("表现优秀，算法理解深入")
        .bind(teacher1_id)
        .execute(db)
        .await?;

    sqlx::query("INSERT INTO grades (enrollment_id, score, comment, updated_by) VALUES (?, ?, ?, ?)")
        .bind(enrollment2_id)
        .bind(92.0)
        .bind("网络知识掌握扎实")
        .bind(teacher1_id)
        .execute(db)
        .await?;

    println!("✅ 测试数据插入完成");
    Ok(())
}

// API处理函数 - 使用真实数据库

// 健康检查
async fn health() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "message": "🎓 教务管理系统 API 运行正常",
        "timestamp": chrono::Utc::now(),
        "version": "1.0.0",
        "database": "SQLite (真实数据库)"
    }))
}

// 用户登录 - 真实数据库验证
async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    println!("🔐 登录请求: {}", payload.username);

    // 从数据库查询用户
    let user = match sqlx::query_as::<_, UserWithPassword>(
        "SELECT id, username, password_hash, email, full_name, student_id, teacher_id, created_at, updated_at FROM users WHERE username = ?"
    )
    .bind(&payload.username)
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => {
            return Ok(Json(json!({
                "success": false,
                "message": "用户名或密码错误"
            })));
        }
        Err(e) => {
            eprintln!("数据库查询错误: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    // 验证密码
    match verify(&payload.password, &user.password_hash) {
        Ok(true) => {
            // 查询用户角色
            let roles: Vec<Role> = sqlx::query_as::<_, Role>(
                "SELECT r.id, r.name, r.description FROM roles r 
                 JOIN user_roles ur ON r.id = ur.role_id 
                 WHERE ur.user_id = ?"
            )
            .bind(user.id)
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();

            // 生成JWT
            let claims = Claims {
                sub: user.id.to_string(),
                username: user.username.clone(),
                exp: (chrono::Utc::now() + chrono::Duration::hours(24)).timestamp() as usize,
            };

            let token = encode(
                &Header::default(),
                &claims,
                &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
            )
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(Json(json!({
                "success": true,
                "message": "登录成功",
                "data": {
                    "token": token,
                    "user": {
                        "id": user.id,
                        "username": user.username,
                        "email": user.email,
                        "full_name": user.full_name,
                        "student_id": user.student_id,
                        "teacher_id": user.teacher_id,
                        "roles": roles,
                        "created_at": user.created_at,
                        "updated_at": user.updated_at
                    }
                }
            })))
        }
        Ok(false) => Ok(Json(json!({
            "success": false,
            "message": "用户名或密码错误"
        }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// 登出
async fn logout() -> Json<serde_json::Value> {
    Json(json!({
        "success": true,
        "message": "登出成功",
        "data": null
    }))
}

// 获取当前用户信息
async fn get_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // 从Authorization头中获取token
    let auth_header = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    
    if !auth_header.starts_with("Bearer ") {
        return Ok(Json(json!({
            "success": false,
            "message": "未提供有效的认证token"
        })));
    }
    
    let token = &auth_header[7..]; // 去掉"Bearer "前缀
    
    // 解码JWT token
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default()
    ).map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    let user_id = token_data.claims.sub.parse::<i64>().map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // 从数据库查询用户信息
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, email, full_name, student_id, teacher_id, created_at, updated_at FROM users WHERE id = ?"
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    match user {
        Some(user) => {
            let roles: Vec<Role> = sqlx::query_as::<_, Role>(
                "SELECT r.id, r.name, r.description FROM roles r 
                 JOIN user_roles ur ON r.id = ur.role_id 
                 WHERE ur.user_id = ?"
            )
            .bind(user.id)
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();

            Ok(Json(json!({
                "success": true,
                "data": {
                    "id": user.id,
                    "username": user.username,
                    "email": user.email,
                    "full_name": user.full_name,
                    "student_id": user.student_id,
                    "teacher_id": user.teacher_id,
                    "roles": roles,
                    "created_at": user.created_at,
                    "updated_at": user.updated_at
                }
            })))
        }
        None => Ok(Json(json!({
            "success": false,
            "message": "用户不存在"
        }))),
    }
}

// 获取用户列表 - 真实数据库查询
async fn get_users(State(state): State<AppState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let users: Vec<User> = sqlx::query_as::<_, User>(
        "SELECT id, username, email, full_name, student_id, teacher_id, created_at, updated_at FROM users"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| {
        eprintln!("查询用户列表错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    // 为每个用户查询角色
    let mut users_with_roles = Vec::new();
    for user in users {
        let roles: Vec<Role> = sqlx::query_as::<_, Role>(
            "SELECT r.id, r.name, r.description FROM roles r 
             JOIN user_roles ur ON r.id = ur.role_id 
             WHERE ur.user_id = ?"
        )
        .bind(user.id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

        users_with_roles.push(json!({
            "id": user.id,
            "username": user.username,
            "email": user.email,
            "full_name": user.full_name,
            "student_id": user.student_id,
            "teacher_id": user.teacher_id,
            "roles": roles,
            "created_at": user.created_at,
            "updated_at": user.updated_at
        }));
    }

    Ok(Json(json!({
        "success": true,
        "data": {
            "data": users_with_roles,
            "total": users_with_roles.len()
        }
    })))
}

// 获取指定用户信息
async fn get_user(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, email, full_name, student_id, teacher_id, created_at, updated_at FROM users WHERE id = ?"
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match user {
        Some(user) => {
            let roles: Vec<Role> = sqlx::query_as::<_, Role>(
                "SELECT r.id, r.name, r.description FROM roles r 
                 JOIN user_roles ur ON r.id = ur.role_id 
                 WHERE ur.user_id = ?"
            )
            .bind(user.id)
            .fetch_all(&state.db)
            .await
            .unwrap_or_default();

            Ok(Json(json!({
                "success": true,
                "data": {
                    "id": user.id,
                    "username": user.username,
                    "email": user.email,
                    "full_name": user.full_name,
                    "student_id": user.student_id,
                    "teacher_id": user.teacher_id,
                    "roles": roles,
                    "created_at": user.created_at,
                    "updated_at": user.updated_at
                }
            })))
        }
        None => Ok(Json(json!({
            "success": false,
            "message": "用户不存在"
        }))),
    }
}

// 获取课程列表 - 真实数据库查询
async fn get_courses(State(state): State<AppState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let courses = sqlx::query(
        r#"
        SELECT c.id, c.code, c.name, c.description, c.credit, c.teacher_id, u.full_name as teacher_name,
               c.created_at, c.updated_at
        FROM courses c
        LEFT JOIN users u ON c.teacher_id = u.id
        "#
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| {
        eprintln!("查询课程列表错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let course_list: Vec<serde_json::Value> = courses
        .iter()
        .map(|row| {
            json!({
                "id": row.get::<i64, _>("id"),
                "code": row.get::<String, _>("code"),
                "name": row.get::<String, _>("name"),
                "description": row.get::<Option<String>, _>("description"),
                "credit": row.get::<i64, _>("credit"),
                "teacher_id": row.get::<Option<i64>, _>("teacher_id"),
                "teacher_name": row.get::<Option<String>, _>("teacher_name"),
                "created_at": row.get::<DateTime<Utc>, _>("created_at"),
                "updated_at": row.get::<DateTime<Utc>, _>("updated_at")
            })
        })
        .collect();

    Ok(Json(json!({
        "success": true,
        "data": {
            "data": course_list,
            "total": course_list.len(),
            "page": 1,
            "per_page": 10,
            "total_pages": 1
        }
    })))
}

// 获取指定课程信息
async fn get_course(
    State(state): State<AppState>,
    Path(course_id): Path<i64>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let course = sqlx::query(
        r#"
        SELECT c.id, c.code, c.name, c.description, c.credit, c.teacher_id, u.full_name as teacher_name,
               c.created_at, c.updated_at
        FROM courses c
        LEFT JOIN users u ON c.teacher_id = u.id
        WHERE c.id = ?
        "#
    )
    .bind(course_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match course {
        Some(row) => Ok(Json(json!({
            "success": true,
            "data": {
                "id": row.get::<i64, _>("id"),
                "code": row.get::<String, _>("code"),
                "name": row.get::<String, _>("name"),
                "description": row.get::<Option<String>, _>("description"),
                "credit": row.get::<i64, _>("credit"),
                "teacher_id": row.get::<Option<i64>, _>("teacher_id"),
                "teacher_name": row.get::<Option<String>, _>("teacher_name"),
                "created_at": row.get::<DateTime<Utc>, _>("created_at"),
                "updated_at": row.get::<DateTime<Utc>, _>("updated_at")
            }
        }))),
        None => Ok(Json(json!({
            "success": false,
            "message": "课程不存在"
        }))),
    }
}

// 获取选课记录 - 真实数据库查询
async fn get_enrollments(State(state): State<AppState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let enrollments = sqlx::query(
        r#"
        SELECT e.id, e.student_id, e.course_id, e.enrollment_date,
               u.full_name as student_name, u.student_id as student_student_id,
               c.name as course_name, c.code as course_code, c.credit as course_credit,
               t.full_name as teacher_name
        FROM enrollments e
        JOIN users u ON e.student_id = u.id
        JOIN courses c ON e.course_id = c.id
        LEFT JOIN users t ON c.teacher_id = t.id
        "#
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| {
        eprintln!("查询选课记录错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let enrollment_list: Vec<serde_json::Value> = enrollments
        .iter()
        .map(|row| {
            json!({
                "id": row.get::<i64, _>("id"),
                "student_id": row.get::<i64, _>("student_id"),
                "course_id": row.get::<i64, _>("course_id"),
                "student_name": row.get::<String, _>("student_name"),
                "student_student_id": row.get::<Option<String>, _>("student_student_id"),
                "course_name": row.get::<String, _>("course_name"),
                "course_code": row.get::<String, _>("course_code"),
                "course_credit": row.get::<i64, _>("course_credit"),
                "teacher_name": row.get::<Option<String>, _>("teacher_name"),
                "enrollment_date": row.get::<DateTime<Utc>, _>("enrollment_date")
            })
        })
        .collect();

    Ok(Json(json!({
        "success": true,
        "data": enrollment_list
    })))
}

// 选课操作 - 真实数据库插入
async fn enroll_course(
    State(state): State<AppState>,
    Json(payload): Json<EnrollmentRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    println!("📚 选课请求: 课程ID {}", payload.course_id);

    // 这里简化处理，假设学生ID为2（student1）
    let student_id = 2i64;

    // 检查是否已选课
    let existing = sqlx::query("SELECT id FROM enrollments WHERE student_id = ? AND course_id = ?")
        .bind(student_id)
        .bind(payload.course_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if existing.is_some() {
        return Ok(Json(json!({
            "success": false,
            "message": "已经选过这门课程"
        })));
    }

    // 插入选课记录
    let result = sqlx::query("INSERT INTO enrollments (student_id, course_id) VALUES (?, ?)")
        .bind(student_id)
        .bind(payload.course_id)
        .execute(&state.db)
        .await
        .map_err(|e| {
            eprintln!("选课失败: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let enrollment_id = result.last_insert_rowid();
    
    // 自动创建成绩记录（初始成绩为0）
    sqlx::query("INSERT INTO grades (enrollment_id, score, comment, updated_by) VALUES (?, ?, ?, ?)")
        .bind(enrollment_id)
        .bind(0.0)
        .bind("初始成绩")
        .bind(student_id) // 使用学生ID作为更新者
        .execute(&state.db)
        .await
        .map_err(|e| {
            eprintln!("创建成绩记录失败: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(json!({
        "success": true,
        "message": "选课成功",
        "data": {
            "id": enrollment_id,
            "student_id": student_id,
            "course_id": payload.course_id,
            "enrollment_date": chrono::Utc::now()
        }
    })))
}

// 获取成绩列表 - 真实数据库查询
async fn get_grades(State(state): State<AppState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let grades = sqlx::query(
        r#"
        SELECT g.id, g.enrollment_id, g.score, g.comment, g.updated_by, g.updated_at,
               u.full_name as student_name, u.student_id as student_student_id,
               c.name as course_name, c.code as course_code
        FROM grades g
        JOIN enrollments e ON g.enrollment_id = e.id
        JOIN users u ON e.student_id = u.id
        JOIN courses c ON e.course_id = c.id
        "#
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| {
        eprintln!("查询成绩列表错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let grade_list: Vec<serde_json::Value> = grades
        .iter()
        .map(|row| {
            json!({
                "id": row.get::<i64, _>("id"),
                "enrollment_id": row.get::<i64, _>("enrollment_id"),
                "student_name": row.get::<String, _>("student_name"),
                "student_student_id": row.get::<Option<String>, _>("student_student_id"),
                "course_name": row.get::<String, _>("course_name"),
                "course_code": row.get::<String, _>("course_code"),
                "score": row.get::<Option<f64>, _>("score"),
                "comment": row.get::<Option<String>, _>("comment"),
                "updated_at": row.get::<DateTime<Utc>, _>("updated_at")
            })
        })
        .collect();

    Ok(Json(json!({
        "success": true,
        "data": grade_list
    })))
}

// 获取指定学生的成绩
async fn get_student_grades(
    State(state): State<AppState>,
    Path(student_id): Path<i64>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let grades = sqlx::query(
        r#"
        SELECT g.id, g.score, g.comment, g.updated_at,
               c.name as course_name, c.code as course_code
        FROM grades g
        JOIN enrollments e ON g.enrollment_id = e.id
        JOIN courses c ON e.course_id = c.id
        WHERE e.student_id = ?
        "#
    )
    .bind(student_id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| {
        eprintln!("查询学生成绩错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let grade_list: Vec<serde_json::Value> = grades
        .iter()
        .map(|row| {
            json!({
                "id": row.get::<i64, _>("id"),
                "course_name": row.get::<String, _>("course_name"),
                "course_code": row.get::<String, _>("course_code"),
                "score": row.get::<Option<f64>, _>("score"),
                "comment": row.get::<Option<String>, _>("comment"),
                "updated_at": row.get::<DateTime<Utc>, _>("updated_at")
            })
        })
        .collect();

    Ok(Json(json!({
        "success": true,
        "data": grade_list
    })))
}

// 更新成绩 - 真实数据库更新
async fn update_grade(
    State(state): State<AppState>,
    Path(grade_id): Path<i64>,
    Json(payload): Json<GradeUpdateRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    println!("📝 更新成绩 ID {}: 分数={:?}, 评语={:?}", grade_id, payload.score, payload.comment);

    let result = sqlx::query(
        "UPDATE grades SET score = ?, comment = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?"
    )
    .bind(payload.score)
    .bind(&payload.comment)
    .bind(grade_id)
    .execute(&state.db)
    .await
    .map_err(|e| {
        eprintln!("更新成绩错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if result.rows_affected() > 0 {
        Ok(Json(json!({
            "success": true,
            "message": "成绩更新成功",
            "data": {
                "id": grade_id,
                "score": payload.score,
                "comment": payload.comment,
                "updated_at": chrono::Utc::now()
            }
        })))
    } else {
        Ok(Json(json!({
            "success": false,
            "message": "成绩记录不存在"
        })))
    }
}

// 创建成绩记录 - 真实数据库插入
async fn create_grade(
    State(state): State<AppState>,
    Json(payload): Json<GradeCreateRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    println!("📝 创建成绩记录: 选课记录ID {}, 分数={:?}, 评语={:?}", payload.enrollment_id, payload.score, payload.comment);

    // 检查选课记录是否存在
    let enrollment_exists: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM enrollments WHERE id = ?"
    )
    .bind(payload.enrollment_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        eprintln!("检查选课记录错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if enrollment_exists.is_none() {
        return Ok(Json(json!({
            "success": false,
            "message": "选课记录不存在"
        })));
    }

    // 检查是否已有成绩记录
    let grade_exists: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM grades WHERE enrollment_id = ?"
    )
    .bind(payload.enrollment_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        eprintln!("检查成绩记录错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if grade_exists.is_some() {
        return Ok(Json(json!({
            "success": false,
            "message": "该选课记录已有成绩"
        })));
    }

    // 插入成绩记录
    let result = sqlx::query(
        "INSERT INTO grades (enrollment_id, score, comment, updated_by) VALUES (?, ?, ?, ?)"
    )
    .bind(payload.enrollment_id)
    .bind(payload.score)
    .bind(&payload.comment)
    .bind(payload.updated_by)
    .execute(&state.db)
    .await
    .map_err(|e| {
        eprintln!("创建成绩记录错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let grade_id = result.last_insert_rowid();

    Ok(Json(json!({
        "success": true,
        "message": "成绩记录创建成功",
        "data": {
            "id": grade_id,
            "enrollment_id": payload.enrollment_id,
            "score": payload.score,
            "comment": payload.comment,
            "updated_by": payload.updated_by,
            "created_at": chrono::Utc::now()
        }
    })))
}

// 退课操作 - 真实数据库删除
async fn unenroll_course(
    State(state): State<AppState>,
    Path(enrollment_id): Path<i64>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    println!("🚫 退课请求: 选课记录ID {}", enrollment_id);

    // 先删除相关的成绩记录
    sqlx::query("DELETE FROM grades WHERE enrollment_id = ?")
        .bind(enrollment_id)
        .execute(&state.db)
        .await
        .map_err(|e| {
            eprintln!("删除成绩记录错误: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // 删除选课记录
    let result = sqlx::query("DELETE FROM enrollments WHERE id = ?")
        .bind(enrollment_id)
        .execute(&state.db)
        .await
        .map_err(|e| {
            eprintln!("退课错误: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    if result.rows_affected() > 0 {
        Ok(Json(json!({
            "success": true,
            "message": "退课成功",
            "data": {
                "enrollment_id": enrollment_id,
                "deleted_at": chrono::Utc::now()
            }
        })))
    } else {
        Ok(Json(json!({
            "success": false,
            "message": "选课记录不存在"
        })))
    }
}

// 更新用户信息
#[derive(Debug, Deserialize)]
struct UpdateUserRequest {
    full_name: Option<String>,
    email: Option<String>,
}

async fn update_user(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
    headers: HeaderMap,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    println!("👤 更新用户信息 ID {}: {:?}", user_id, payload);
    
    // 验证JWT token并获取当前用户ID
    let current_user_id = match extract_user_id_from_headers(&headers, &state.jwt_secret) {
        Ok(id) => id,
        Err(status) => return Err(status),
    };
    
    // 检查权限：用户只能修改自己的信息，管理员可以修改所有用户信息
    if current_user_id != user_id {
        // 检查当前用户是否是管理员
        let is_admin = check_user_is_admin(&state.db, current_user_id).await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        
        if !is_admin {
            return Err(StatusCode::FORBIDDEN);
        }
    }

    let result = sqlx::query(
        "UPDATE users SET full_name = COALESCE(?, full_name), email = COALESCE(?, email), updated_at = CURRENT_TIMESTAMP WHERE id = ?"
    )
    .bind(&payload.full_name)
    .bind(&payload.email)
    .bind(user_id)
    .execute(&state.db)
    .await
    .map_err(|e| {
        eprintln!("更新用户信息错误: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if result.rows_affected() > 0 {
        // 查询更新后的用户信息
        let updated_user = sqlx::query_as::<_, User>(
            "SELECT id, username, email, full_name, student_id, teacher_id, created_at, updated_at FROM users WHERE id = ?"
        )
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(Json(json!({
            "success": true,
            "message": "用户信息更新成功",
            "data": {
                "id": updated_user.id,
                "username": updated_user.username,
                "email": updated_user.email,
                "full_name": updated_user.full_name,
                "student_id": updated_user.student_id,
                "teacher_id": updated_user.teacher_id,
                "updated_at": updated_user.updated_at
            }
        })))
    } else {
        Ok(Json(json!({
            "success": false,
            "message": "用户不存在"
        })))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    tracing_subscriber::fmt().init();

    println!("🚀 启动教务管理系统后端 (真实数据库版本)");

    // 连接 SQLite 数据库 - 使用当前目录
    let database_url = "sqlite:./educational_system.db";
    println!("📊 正在连接数据库: {}", database_url);

    // 确保数据库文件可以创建
    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(
            SqliteConnectOptions::new()
                .filename("./educational_system.db")
                .create_if_missing(true)
        )
        .await?;

    println!("✅ 数据库连接成功!");

    // 初始化数据库表结构
    init_database(&db).await?;

    // 插入测试数据
    seed_data(&db).await?;

    // 应用状态
    let state = AppState {
        db,
        jwt_secret: "educational-system-secret-key".to_string(),
    };

    // CORS配置
    let cors = CorsLayer::permissive();

    // 构建完整的路由 - 真实数据库版本
    let app = Router::new()
        .route("/", get(|| async { "🎓 教务管理系统 API (真实数据库) 正在运行！" }))
        .route("/health", get(health))
        // 认证相关API
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(get_me))
        // 用户管理API
        .route("/api/users", get(get_users))
        .route("/api/users/:id", get(get_user).put(update_user))
        // 课程管理API
        .route("/api/courses", get(get_courses))
        .route("/api/courses/:id", get(get_course))
        // 选课管理API
        .route("/api/enrollments", get(get_enrollments).post(enroll_course))
        .route("/api/enrollments/:id", axum::routing::delete(unenroll_course))
        // 成绩管理API
        .route("/api/grades", get(get_grades).post(create_grade))
        .route("/api/users/:id/grades", get(get_student_grades))
        .route("/api/grades/:id", put(update_grade))
        .layer(cors)
        .with_state(state);

    // 启动服务器
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("");
    println!("🎉 教务管理系统后端API启动成功!");
    println!("📍 服务器地址: http://{}", addr);
    println!("🔍 健康检查: http://{}/health", addr);
    println!("");
    println!("💾 数据库功能:");
    println!("   ✅ SQLite 数据库连接");
    println!("   ✅ 真实的用户认证");
    println!("   ✅ 完整的CRUD操作");
    println!("   ✅ 数据持久化存储");
    println!("");
    println!("📚 API接口 (真实数据库):");
    println!("🔐 认证: POST /api/auth/login, GET /api/auth/me");
    println!("👥 用户: GET /api/users, GET /api/users/:id, PUT /api/users/:id");
    println!("📚 课程: GET /api/courses, GET /api/courses/:id");
    println!("🎯 选课: GET /api/enrollments, POST /api/enrollments, DELETE /api/enrollments/:id");
    println!("📝 成绩: GET /api/grades, PUT /api/grades/:id");
    println!("");
    println!("💡 前端地址: http://127.0.0.1:8080");
    println!("🧪 测试账号: admin/123456, student1/123456, teacher1/123456");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}