# 简易教务管理系统详细设计方案

## 一、技术栈选型

### 后端技术栈
| 组件 | 选型 | 优势 |
|------|------|------|
| Web框架 | Axum | 基于Tokio的现代框架，类型安全，路由设计清晰，适合构建RESTful API |
| 数据库 | PostgreSQL | 支持复杂查询和事务，适合处理教务系统中的多表关联关系 |
| 数据库访问 | SQLx | 提供编译时SQL验证，防止SQL注入，支持异步操作 |
| 认证授权 | JWT + bcrypt | 无状态认证，适合前后端分离架构，密码安全存储 |
| 日志系统 | tracing + tracing-subscriber | 结构化日志，支持不同级别日志输出和过滤 |
| 配置管理 | config | 支持多环境配置，方便开发和生产环境切换 |
| API文档 | utoipa + utoipa-swagger-ui | 自动生成OpenAPI文档，便于前后端协作 |
| 数据验证 | validator | 提供数据模型验证功能，确保输入数据合法性 |

### 前端技术栈
| 组件 | 选型 | 优势 |
|------|------|------|
| 框架 | Yew | 成熟的Rust前端框架，组件化开发，虚拟DOM，性能优异 |
| 构建工具 | Trunk | 专为Yew设计的构建工具，支持热重载，简化Wasm打包流程 |
| 状态管理 | yewdux | 类似Redux的状态管理库，适合管理全局状态 |
| 路由 | yew_router | Yew官方路由库，支持嵌套路由和参数传递 |
| HTTP客户端 | reqwest + wasm-bindgen | 支持异步请求，与Rust后端保持一致的HTTP客户端体验 |
| UI组件 | yew-components + Tailwind CSS | 提供基础UI组件，配合Tailwind实现响应式设计 |
| 表单处理 | yew-hooks | 提供表单处理钩子，简化表单验证和状态管理 |

## 二、系统架构设计

### 整体架构
采用前后端分离架构：
- 前端：Rust + Yew编译为Wasm，运行在浏览器中
- 后端：Rust + Axum提供RESTful API
- 通信：前端通过HTTP/HTTPS调用后端API
- 数据存储：PostgreSQL数据库

### 后端架构分层
1. **路由层（Routes）**：定义API端点，负责请求分发
2. **中间件层（Middleware）**：处理认证、日志、错误处理等横切关注点
3. **处理层（Handlers）**：处理具体请求，调用服务层方法
4. **服务层（Services）**：实现核心业务逻辑，事务控制
5. **数据访问层（Repositories）**：与数据库交互，执行CRUD操作
6. **模型层（Models）**：定义数据结构、验证规则和业务实体

### 前端架构分层
1. **组件层（Components）**：页面和UI组件，分为页面组件和通用组件
2. **状态管理层（Store）**：使用yewdux管理全局状态（用户信息、权限等）
3. **服务层（Services）**：封装与后端API的交互逻辑
4. **路由层（Router）**：管理页面导航和路由守卫
5. **工具层（Utils）**：通用工具函数（日期处理、格式转换等）

## 三、数据库设计

### 核心表结构

1. **users（用户表）**
```sql
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) UNIQUE NOT NULL,
    password_hash VARCHAR(100) NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    full_name VARCHAR(100) NOT NULL,
    student_id VARCHAR(20) UNIQUE, -- 学生号，可为NULL
    teacher_id VARCHAR(20) UNIQUE, -- 教师号，可为NULL
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

2. **roles（角色表）**
```sql
CREATE TABLE roles (
    id SERIAL PRIMARY KEY,
    name VARCHAR(20) UNIQUE NOT NULL, -- student, teacher, admin
    description TEXT
);
```

3. **user_roles（用户角色关联表）**
```sql
CREATE TABLE user_roles (
    user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    role_id INTEGER REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id)
);
```

4. **courses（课程表）**
```sql
CREATE TABLE courses (
    id SERIAL PRIMARY KEY,
    code VARCHAR(20) UNIQUE NOT NULL, -- 课程代码
    name VARCHAR(100) NOT NULL, -- 课程名称
    description TEXT,
    credit INTEGER NOT NULL, -- 学分
    teacher_id INTEGER REFERENCES users(id) ON DELETE SET NULL, -- 授课教师
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

5. **enrollments（选课表）**
```sql
CREATE TABLE enrollments (
    id SERIAL PRIMARY KEY,
    student_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    course_id INTEGER REFERENCES courses(id) ON DELETE CASCADE,
    enrollment_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (student_id, course_id)
);
```

6. **grades（成绩表）**
```sql
CREATE TABLE grades (
    id SERIAL PRIMARY KEY,
    enrollment_id INTEGER REFERENCES enrollments(id) ON DELETE CASCADE UNIQUE,
    score DECIMAL(5,2) CHECK (score >= 0 AND score <= 100), -- 百分制成绩
    comment TEXT,
    updated_by INTEGER REFERENCES users(id) ON DELETE SET NULL, -- 录入成绩的教师
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

## 四、API设计

采用RESTful风格设计API，主要端点如下：

### 认证相关
- `POST /api/auth/login` - 用户登录
- `POST /api/auth/logout` - 用户登出
- `GET /api/auth/me` - 获取当前登录用户信息

### 用户管理
- `GET /api/users` - 获取用户列表（管理员）
- `GET /api/users/{id}` - 获取指定用户信息
- `POST /api/users` - 创建用户（管理员）
- `PUT /api/users/{id}` - 更新用户信息
- `DELETE /api/users/{id}` - 删除用户（管理员）

### 课程管理
- `GET /api/courses` - 获取课程列表
- `GET /api/courses/{id}` - 获取指定课程信息
- `POST /api/courses` - 创建课程（教师/管理员）
- `PUT /api/courses/{id}` - 更新课程信息（教师/管理员）
- `DELETE /api/courses/{id}` - 删除课程（管理员）

### 选课管理
- `GET /api/enrollments` - 获取选课记录
- `GET /api/users/{id}/enrollments` - 获取指定用户的选课记录
- `POST /api/enrollments` - 选课
- `DELETE /api/enrollments/{id}` - 退课

### 成绩管理
- `GET /api/courses/{id}/grades` - 获取指定课程的成绩列表（教师）
- `GET /api/users/{id}/grades` - 获取指定学生的成绩列表
- `POST /api/grades` - 录入成绩（教师）
- `PUT /api/grades/{id}` - 更新成绩（教师）

## 五、前端页面设计

### 主要页面
1. **登录页** - 用户登录入口
2. **首页/仪表盘** - 展示系统概览和快捷操作
3. **用户管理页** - 管理员管理用户信息
4. **课程列表页** - 展示所有课程，支持筛选和搜索
5. **课程详情页** - 展示课程详情、选课学生和成绩
6. **选课页面** - 学生选择课程
7. **我的课程页** - 学生查看已选课程
8. **成绩管理页** - 教师录入和管理成绩
9. **个人信息页** - 用户查看和编辑个人信息

### 页面流程图
```
登录页 → 首页/仪表盘
首页/仪表盘 → 用户管理页（管理员）
首页/仪表盘 → 课程列表页
课程列表页 → 课程详情页
课程详情页 → 选课操作（学生）
课程详情页 → 成绩管理页（教师）
首页/仪表盘 → 我的课程页（学生）
首页/仪表盘 → 个人信息页
```

