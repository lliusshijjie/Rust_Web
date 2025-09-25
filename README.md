# 🎓 教务管理系统

基于 Rust 全栈技术构建的现代化教务管理系统，采用前后端分离架构，提供完整的学生选课、成绩管理和用户管理功能。

## 📋 项目概述

这是一个功能完整的教务管理系统，支持学生选课、教师成绩管理、管理员用户管理等核心功能，并使用真实的数据库进行数据持久化存储。

### ✨ 主要特性

- 🔐 **用户认证**: JWT 无状态认证，支持多角色权限控制（管理员、教师、学生）
- 📚 **课程管理**: 课程浏览、选课与退课功能
- 📊 **成绩管理**: 成绩录入、查看与统计分析
- 👥 **用户管理**: 管理员管理系统用户
- 🎨 **现代UI**: 基于 Tailwind CSS 的响应式设计
- ⚡ **高性能**: Rust + WebAssembly 带来极致性能
- 💾 **数据持久化**: 使用 SQLite 数据库存储所有数据

## 🏗️ 技术架构

### 前端技术栈
- **框架**: Yew (Rust WebAssembly 前端框架)
- **构建工具**: Trunk
- **状态管理**: yewdux
- **路由**: yew-router
- **HTTP客户端**: gloo-net
- **存储**: gloo_storage
- **样式**: Tailwind CSS

### 后端技术栈
- **框架**: Axum (高性能异步 Web 框架)
- **数据库**: SQLite + SQLx
- **认证**: JWT + bcrypt
- **日志**: tracing
- **时间处理**: chrono
- **错误处理**: anyhow

## 📁 项目结构

```
Rust_Web/
├── README.md               # 项目总览
├── Web.md                  # 系统设计文档
├── backend/                # 后端 API (Axum + SQLite)
│   ├── Cargo.lock          # Rust 依赖锁文件
│   ├── Cargo.toml          # Rust 依赖配置
│   ├── config.example.env  # 环境变量配置示例
│   ├── educational_system.db  # SQLite 数据库文件
│   └── src/                # 后端源代码
│       └── main.rs         # 后端主入口文件
└── frontend/               # 前端应用 (Yew + WebAssembly)
    ├── Cargo.lock          # Rust 依赖锁文件
    ├── Cargo.toml          # Rust 依赖配置
    ├── README.md           # 前端文档
    ├── Trunk.toml          # Trunk 构建配置
    ├── assets/             # 静态资源
    ├── index.html          # HTML 入口文件
    ├── input.css           # Tailwind CSS 输入文件
    ├── package.json        # npm 依赖配置
    ├── src/                # 前端源代码
    │   ├── full_app.rs     # 主应用组件和路由
    │   └── lib.rs          # Web 应用入口点
    └── tailwind.config.js  # Tailwind CSS 配置
```

## 🚀 快速开始

### 环境准备

1. **安装 Rust 和 WebAssembly 工具链**
   ```bash
   # 安装 Rust
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # 添加 WebAssembly 目标
   rustup target add wasm32-unknown-unknown
   
   # 安装 Trunk 构建工具
   cargo install --locked trunk
   ```

2. **安装 Node.js 和 npm**
   - 推荐使用最新的 LTS 版本
   - 用于前端 Tailwind CSS 编译

### 启动前端开发服务器

```bash
cd frontend
npm install          # 安装 npm 依赖
npm run dev          # 启动开发服务器
```

前端服务器将在 http://127.0.0.1:8080 上运行

### 启动后端 API 服务器

```bash
cd backend
cargo run            # 启动后端服务器
```

后端服务器将在 http://127.0.0.1:3000 上运行

## 👥 用户角色

### 🎓 学生 (Student)
- 浏览和搜索课程
- 在线选课/退课
- 查看个人课程表
- 查看成绩和学分
- 管理个人信息

### 👨‍🏫 教师 (Teacher)
- 查看授课课程
- 管理课程基本信息
- 查看选课学生列表
- 录入和修改学生成绩
- 查看成绩统计

### 🔧 管理员 (Admin)
- 用户账号管理
- 课程信息管理
- 系统数据统计
- 权限配置管理
- 系统监控维护

## 📊 功能模块

### 🔐 认证授权模块
- 用户登录/登出
- JWT Token 管理
- 基于角色的权限控制
- 会话状态持久化

### 📚 课程管理模块
- 课程信息浏览
- 课程分类和搜索
- 选课/退课功能
- 课程容量控制

### 📝 成绩管理模块
- 成绩录入和修改
- 成绩统计分析
- 成绩查询

### 👤 用户管理模块
- 用户信息管理
- 角色权限分配

## 🔍 API 接口

系统提供完整的 RESTful API，主要端点包括:

```
# 认证相关
POST   /api/auth/login      # 用户登录
POST   /api/auth/logout     # 用户登出
GET    /api/auth/me         # 获取当前用户信息

# 用户管理
GET    /api/users           # 获取用户列表
GET    /api/users/:id       # 获取用户详情
PUT    /api/users/:id       # 更新用户信息

# 课程管理
GET    /api/courses         # 获取课程列表
GET    /api/courses/:id     # 获取课程详情

# 选课管理
GET    /api/enrollments     # 获取选课记录
POST   /api/enrollments     # 选课
DELETE /api/enrollments/:id # 退课

# 成绩管理
GET    /api/grades          # 获取成绩列表
POST   /api/grades          # 录入成绩
GET    /api/users/:id/grades # 获取学生成绩
PUT    /api/grades/:id      # 更新成绩

# 健康检查
GET    /health              # 服务器健康检查
```

## 🧪 测试账号

系统内置了三个测试账号，可以直接登录体验：

- **管理员账号**: admin/123456
- **学生账号**: student1/123456
- **教师账号**: teacher1/123456

## 📖 文档

- [系统设计文档](./Web.md) - 详细的系统架构和设计方案
- [前端开发文档](./frontend/README.md) - 前端开发指南
- [后端API文档](http://127.0.0.1:3000) - 后端API文档

## 🤝 贡献指南

欢迎参与项目开发！请遵循以下步骤：

1. Fork 项目仓库
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送分支 (`git push origin feature/AmazingFeature`)
5. 创建 Pull Request

## 📄 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

## 📞 联系方式

如有问题或建议，请通过以下方式联系：

- 创建 [Issue](../../issues)
- 发送邮件
- 项目讨论区

---

**注意**: 本项目适用于教育目的，展示 Rust 全栈 Web 开发的最佳实践。
