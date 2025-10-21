# Tock-Be 通讯架构说明

## 概述

本项目支持两种运行模式:

1. **Tauri 集成模式** (默认): 由 Tauri 应用调用,通过回调函数发送事件
2. **单机模拟模式** (`-m` 或 `--mono`): 独立运行,使用 channel 在两个线程间通信

## 通讯方案

### 1. 单机模拟模式 (-m)

**使用技术**: `crossbeam-channel` (无界 channel)

**架构**:
```
┌─────────────────┐    AppEvent    ┌─────────────────┐
│  观察线程       │  ───────────>  │  记录线程       │
│  (observe)      │   (Channel)    │  (recorder)     │
└─────────────────┘                └─────────────────┘
```

**优点**:
- 线程安全
- 高性能,无锁设计
- 支持多生产者多消费者
- 可以处理大量事件而不阻塞

**运行方式**:
```bash
cargo run -- -m
```

### 2. Tauri 集成模式

**使用技术**: Tauri Command + Event 系统

**架构**:
```
┌──────────────┐   invoke    ┌──────────────┐   emit    ┌──────────────┐
│  Frontend    │ ──────────> │  Tauri Core  │ <───────  │  observe()   │
│  (JS/TS)     │ <────────── │  (Rust)      │           │  (Backend)   │
└──────────────┘   listen    └──────────────┘           └──────────────┘
```

**实现示例**:

#### Rust 端 (Tauri 命令)

<!-- ```rust
use tauri::{AppHandle, Emitter};
use crate::lib::tock::observe;
use crate::lib::tock::events::{AppEvent, CallbackEventEmitter};

#[tauri::command]
async fn start_observe(app_handle: AppHandle) -> Result<(), String> {
    // 创建回调事件发射器
    let emitter = CallbackEventEmitter::new(move |event: AppEvent| {
        // 将事件发送到前端
        let _ = app_handle.emit("app-event", event.to_json());
    });

    // 在后台线程启动 observe
    std::thread::spawn(move || {
        observe::observe_with_emitter(Box::new(emitter));
    });

    Ok(())
}

#[tauri::command]
async fn stop_observe() -> Result<(), String> {
    // TODO: 实现停止逻辑
    Ok(())
}
``` -->

可以继续使用 `crossbeam_channel`

#### 前端 (TypeScript)

```typescript
import { invoke, listen } from '@tauri-apps/api/core';

// 启动观察
async function startObserve() {
  await invoke('start_observe');
}

// 监听应用事件
await listen('app-event', (event) => {
  const appEvent = JSON.parse(event.payload);
  console.log('收到应用事件:', appEvent);

  // 处理不同类型的事件
  if (appEvent.AppStarted) {
    console.log('应用启动:', appEvent.AppStarted);
  } else if (appEvent.AppStopped) {
    console.log('应用停止:', appEvent.AppStopped);
  } else if (appEvent.AppSwitched) {
    console.log('应用切换:', appEvent.AppSwitched);
  }
});

// 启动
startObserve();
```

## 事件类型

```rust
pub enum AppEvent {
    AppStarted {
        app_id: String,
        app_name: String,
        start_time: DateTime<Utc>,
    },
    AppStopped {
        app_id: String,
        app_name: String,
        end_time: DateTime<Utc>,
    },
    AppSwitched {
        from_app_id: Option<String>,
        to_app_id: String,
        to_app_name: String,
        switch_time: DateTime<Utc>,
    },
}
```

## 下一步需要实现

1. **修改 `observe` 函数**: 接受 `EventEmitter` 参数
   ```rust
   pub fn observe_with_emitter(emitter: Box<dyn EventEmitter>) {
       // 在检测到应用变化时调用
       emitter.emit(AppEvent::AppStarted { ... });
   }
   ```

2. **数据持久化**: 在记录线程中将事件保存到数据库
   ```rust
   async fn save_event_to_db(event: &AppEvent) {
       // 使用 sqlx 保存到数据库
   }
   ```

3. **Tauri 集成**:
   - 添加 `tauri` 依赖
   - 注册命令到 Tauri
   - 在前端监听事件

## 为什么选择这些技术?

### Channel (单机模式)
- ✅ Rust 标准库和生态的最佳实践
- ✅ 零成本抽象,性能优秀
- ✅ 类型安全,编译时检查
- ✅ 支持背压控制

### Tauri Event (集成模式)
- ✅ Tauri 官方推荐方式
- ✅ 原生支持序列化/反序列化
- ✅ 前后端类型一致
- ✅ 支持多窗口广播

## 其他可选方案

如果未来需要更复杂的功能,可以考虑:

1. **IPC** (进程间通信)
   - 使用 Unix Socket / Named Pipe
   - 适合跨进程通信

2. **gRPC / tonic**
   - 适合微服务架构
   - 支持双向流

3. **WebSocket**
   - 适合需要推送的 Web 应用
   - 支持实时通信

但对于当前需求,Channel + Tauri Event 是最简洁高效的方案。
