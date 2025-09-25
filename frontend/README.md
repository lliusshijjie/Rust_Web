# 教务管理系统 - 前端

基于 Yew 框架构建的现代化教务管理系统前端应用。

## 技术栈

- **框架**: Yew (Rust WebAssembly 前端框架)
- **构建工具**: Trunk
- **状态管理**: yewdux
- **路由**: yew-router
- **HTTP客户端**: gloo-net
- **样式**: Tailwind CSS
- **语言**: Rust

## 功能特性

- 🔐 用户认证 (登录/登出)
- 📊 个性化仪表盘
- 📚 课程管理 (浏览、选课、详情)
- 👥 用户管理 (管理员)
- 📝 成绩管理 (教师)
- 👤 个人信息管理
- 🎨 响应式设计

## 开发环境要求

1. **Rust** (1.70+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **WebAssembly 目标**
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

3. **Trunk** (构建工具)
   ```bash
   cargo install --locked trunk
   ```

4. **Node.js** (用于 Tailwind CSS)
   ```bash
   # Windows 下载: https://nodejs.org/
   npm install
   ```

## 快速开始

1. **安装依赖**
   ```bash
   cd frontend
   npm install  # 安装 Tailwind CSS
   ```

2. **启动开发服务器**
   ```bash
   # 构建 CSS (另一个终端运行)
   npm run css:build
   
   # 启动开发服务器
   npm run dev
   ```

3. **访问应用**
   打开浏览器访问: http://127.0.0.1:8080

## 项目结构

```
frontend/
├── src/
│   ├── app.rs                # 主应用组件
│   ├── main.rs              # 应用入口
│   ├── components/          # UI 组件
│   │   ├── layout/          # 布局组件
│   │   ├── common/          # 通用组件
│   │   └── pages/           # 页面组件
│   ├── router/              # 路由配置
│   ├── services/            # API 服务
│   ├── store/               # 状态管理
│   ├── types/               # 类型定义
│   └── utils/               # 工具函数
├── assets/                  # 静态资源
├── Cargo.toml              # Rust 依赖
├── Trunk.toml              # 构建配置
├── tailwind.config.js      # Tailwind 配置
└── index.html              # HTML 模板
```

## 用户角色

### 学生 (Student)
- 浏览课程列表
- 选课/退课
- 查看已选课程
- 查看成绩
- 管理个人信息

### 教师 (Teacher)
- 查看授课课程
- 管理课程信息
- 录入/修改学生成绩
- 查看选课学生列表

### 管理员 (Admin)
- 用户管理 (创建、修改、删除用户)
- 课程管理 (创建、修改、删除课程)
- 系统监控和维护
- 全局数据查看

## 构建部署

1. **生产构建**
   ```bash
   npm run build
   ```

2. **部署文件**
   构建完成后，`dist/` 目录包含所有静态文件，可直接部署到任何静态文件服务器。

## API 配置

默认后端 API 地址: `http://localhost:3000/api`

如需修改，请编辑 `src/services/api.rs` 中的 `API_BASE_URL` 常量。

## 开发说明

- 所有组件都是函数式组件，使用 `#[function_component]` 宏
- 使用 yewdux 进行全局状态管理
- API 调用统一通过 services 层处理
- 样式使用 Tailwind CSS 原子类
- 路由使用 yew-router，支持参数传递

## 测试账号

开发时可使用以下测试账号 (需后端支持):

```
学生账号:
- 用户名: student1  密码: 123456

教师账号:
- 用户名: teacher1  密码: 123456

管理员账号:
- 用户名: admin     密码: 123456
```

## 故障排除

1. **编译错误**: 确保 Rust 版本 >= 1.70
2. **样式问题**: 检查 Tailwind CSS 是否正常构建
3. **网络错误**: 确认后端 API 服务是否启动
4. **页面空白**: 检查浏览器控制台是否有 JavaScript 错误

## 贡献

欢迎提交 Issue 和 Pull Request！

## 许可证

MIT License
