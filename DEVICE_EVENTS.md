# 设备事件监听实现说明

## 当前状态

项目已成功实现了以下功能：

### ✅ 已完成

1. **前台窗口切换事件**
   - 使用 Windows 事件钩子 (`EVENT_SYSTEM_FOREGROUND`)
   - 捕获窗口切换并发送 `AppComeToForeground` 事件
   - 包含进程名和窗口标题

2. **事件系统架构**
   - 定义了 `AppEvent` enum 包含两种事件类型
   - 设计了 `EventEmitter` trait 支持多种实现方式
   - 单机模式使用 crossbeam_channel 进行线程间通信

3. **设备事件监听框架**
   - 创建了 `device_monitor` 模块用于系统事件监听
   - 当前实现可检测电源状态变化
   - 框架为未来添加更多事件类型预留了空间

### ⚠️ 限制与未来改进

**屏幕锁定/睡眠/关机事件的完整实现** 需要更复杂的 Windows API：

1. **屏幕锁定检测** - 需要使用：
   ```
   - WTSRegisterSessionNotification() + WM_WTSSESSION_CHANGE
   - 或使用 WMI 的 Win32_SystemEventSession
   ```

2. **睡眠/唤醒检测** - 需要使用：
   ```
   - 隐藏窗口 + WM_POWERBROADCAST
   - 或 RegisterPowerSettingNotification()
   - 或 WMI 的 Win32_PowerManagementEvent
   ```

3. **关机检测** - 需要使用：
   ```
   - WM_QUERYENDSESSION / WM_ENDSESSION
   - 需要创建消息窗口来接收这些消息
   ```

## 推荐的完整实现方案

### 方案 A：使用隐藏窗口 (推荐)

```rust
// 创建隐藏窗口来接收 WM_POWERBROADCAST 等消息
unsafe fn create_hidden_window_for_events() {
    // 1. 注册窗口类
    // 2. 创建隐藏窗口
    // 3. RegisterPowerSettingNotification()
    // 4. 在窗口过程中处理 WM_POWERBROADCAST 消息
}
```

### 方案 B：使用 WMI (最可靠)

```rust
// 使用 WMI 事件查询来监听系统事件
// Win32_PowerManagementEvent
// Win32_ProcessStartTrace
```

## 当前代码结构

```
src/lib/tock/
├── events.rs              // 事件定义
├── device_monitor.rs      // 设备事件监听 (框架)
├── observe_windows.rs     // 前台窗口监听 (已完成)
└── observe.rs             // 主观察者接口
```

## 使用示例

```rust
// 运行单机模式
cargo run -- -m

// 输出示例：
// [记录] 应用切换到前台: Visual Studio Code (Code.exe) at 2025-10-21T14:00:00Z
// [记录] 应用切换到前台: Chrome (chrome.exe) at 2025-10-21T14:01:00Z
```

## 下一步

1. **实现完整的设备事件监听**
   - 创建隐藏窗口接收 Windows 消息
   - 实现 WM_POWERBROADCAST 处理
   - 触发相应的 OffDevice 事件

2. **集成 Tauri**
   - 使用 CallbackEventEmitter 替代 ChannelEventEmitter
   - 将事件发送到前端

3. **数据持久化**
   - 实现事件保存到数据库
   - 添加统计分析功能
