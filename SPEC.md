# Koris Binary 1 · KP-01
唯一客户端线协议。msgtrans 管理帧、方向、压缩、超时、关联 ID 和连接。操作码见 src/binary.rs 的 BizType 表，固定 u8，不复用废弃值。请求和响应沿用 msgtrans Request/Response，WatchPush 仅服务端 OneWay，SessionProbe 仅服务端 Request。写超时结果未知，不盲重试。管理 HTTP 与存储格式独立。

## 建连
所有整数大端。首个请求必须为 Hello(01) min:u16 max:u16 capabilities:u64。成功响应 status:u16=0 version:u16=1 negotiated:u64 cluster_id:u64。无交集、重复 Hello 或错误方向拒绝。能力取交集，位 0 合并、1 恢复、2 portable、3 分页。v1 只协商低四位，集群标识为非零值。后续按部署策略进入 AwaitingAuth 或 Ready。Authenticate 交换凭据，Bind 绑定连接，断线清除，重新验证，严禁串用身份。认证检查覆盖每次调用和 Watch。禁用旧 JSON 协议和明文回退。会话租约恢复独立验证证明和代次。

## 编码和边界
解压后上限 1048576，检查剩余空间再分配，拒绝截断、尾随、未知判别、保留位、无效 UTF-8、重复字段和超限集合。Key 和 Value 使用原始字节。KvPut 为 flags:u8 key:u16+bytes value:u32+bytes [lease:i64]。缺键、空值、错误分开。错误响应 status:u16 非零，诊断禁止含凭据。跨语言使用同一组合法与非法向量。SubscriptionId 跨多次推送，不复用 message_id。订阅前注册有界队列，关闭后隔离迟到事件。

## 一致性
固定 R 读取所有分页，从 R+1 订阅。压缩或溢出后丢弃部分结果并重读。hint 仅触发刷新。快照按 cluster_id/history_id/namespace/scope 隔离，串行提交，拒绝低于已应用或已落盘水位的版本，拒绝同版摘要冲突。历史切换须授权、审计、独立验证新基线。不得持久化凭据。

## 常规载荷

操作编号唯一来源为 [BizType](src/binary.rs)，字段字典为 [fields.rs](src/fields.rs)。编号固定且禁止重新分配。Kotlin 侧用 check-protocol.py 核对表与 [互通样例](vectors.tsv)。msgtrans 的 message_id 只用于单次传输，Session、Lease 和订阅 ID 必须独立。业务操作以 biz_type 分派，响应从等待中的请求得知操作类型。

- Hello 之外的请求按操作读取字段记录。Bind (02) 仅携带 token，在 Hello 后显式绑定原有凭据。Authenticate (50) 用于交换用户名和密码获取凭据。连接不得切换已绑定身份。业务权限由服务端逐次校验。令牌未绑定且已启用认证时，受保护服务拒绝执行。
- KvPut (11) 默认 flags 0，无租约。1 表示跟随 i64 租约。2 表示扩展 Put 字段记录，支持 prev_kv、ignore_value、ignore_lease。其他值拒绝。
- 通用响应为大端 status:u16。0 后为结果记录，1–16 后为 u32 长度的 UTF-8 错误信息。具体编号见 ErrorCode。SessionProbe (42) 请求为空，成功应答仅有 00 00。
- WatchPush (22) 先写正整数 id:u64 和 kind:u8。1 后为事件记录，2 后为正整数 batches:u32，3 后为取消记录，4 后为错误码 u16。合并批次数只供统计。canceled、压缩、错误或队列溢出后刷新。每连接至多 16 项，窗口 0 或 1–1000 ms。
- 记录和数组嵌套最多 24 层，总节点上限 65536。字段编号 1–120，重复和未定义编号拒绝。写端按字段原名的字典序输出。字节数组在请求中作为原始数据传输，配置文档和业务值属于应用内容。内部模型转换不改变存储格式。

| 类型标记 u8 | 后续内容 |
| --- | --- |
| 0 | 空 |
| 1 / 2 | false / true |
| 3 / 4 | i64 / u64 |
| 5 / 8 | u32 字节数及 UTF-8 / 原始字节 |
| 6 | u16 数量及带标记的各元素 |
| 7 | u16 数量，每项为字段号 u8 和带标记的值 |

无操作字符串、外层对象名、传输 ID 或每请求令牌。新旧集群应隔离切换，双方须使用同一代二进制协议。不得根据解码失败切换 JSON。

### 可选维护状态订阅

复用 Status (0x61) 和字段 84 `progress_notify`。普通 Status 请求不订阅。发送仅含 `progress_notify=true` 的记录，在现有鉴权和 Status 处理成功后，服务端在结果记录内返回同名 true。未收到显式确认不得假定支持。关闭计划移交时返回 12。注册按连接去重，断开清除。没有额外请求 ID、Watch ID 或心跳。

仅对已订阅连接，计划停机时通过 msgtrans OneWay 发送 Status，沿用成功应答二进制编码，结果仅含字段 42 `errors`，数组只有一个字符串 `DRAINING`。该提示只作用于收到消息的连接，不能据此摘除其他成员。它可能先于订阅应答到达，也可能丢失。无确认、无重放，断连单独处理。服务端的排空和一致性不依赖消息送达。

### SDK 维护订阅验收

Rust 的 `Client::monitor_maintenance` 与 Kotlin 的 `monitorMaintenance` 共用上述二进制契约。订阅前已存在的收包循环负责处理通知，确认响应不得清除已收到的终态。无通知断开记为 Disconnected，已收到 Draining 的连接保持摘除。重新登记只使用新连接。调用方选择同一作用域和凭据的节点，拒绝重复成员及跨集群混用。只有连接仍可用且当前 Status 自报为 Leader 的成员可返回。发现预算只覆盖 Status，不能保证后续操作有多数派。旧引用收到终态后发起新业务调用返回 14。已发送写入发生超时须单独核对，不自动重放。

msgtrans 533505f 在请求取消或超时后可能把失配 Response 和 OneWay 一起交给 ClientEvent::Message。二者都可携带 Status 的 biz_type。只能由精确的 DRAINING 载荷触发摘除。正常 Status 回包（含 header.member_id）和错误回包不得改变路由状态或关闭连接。其它非法载荷关闭该连接。复验时在真实响应抵达代理后取消请求，再放行迟到响应，验证后续 Status 正常。单独阻断维护通知直至 EOF，预期仅出现 Disconnected。

### RP-14 • Binary 1 admission semantics

For one direct write, status 8 plus exactly one of the following UTF-8 diagnostic tokens identifies refusal before submission to Raft. The tokens are reserved, case sensitive and never localized.

- `proposal queue saturated` covers a full data queue or expired queue budget.
- `request capacity exhausted` covers a full request gate before dispatch.

Other status 8 responses include response encoding overflow and convey no proof about commit. Neither a deadline (4), unavailability (14), a disconnect, nor failure decoding a reply proves non-commit. Never infer safety by substring, or extend one attempt's refusal to a prior ambiguous attempt. Draining members retain status 14. The frame layout and code assignments are unchanged.

The published crate `koris-protocol = "=0.1.0"` implements Koris Binary 1. Consumers use the registry checksum in Cargo.lock. The crate version does not select the wire version.
