# Koris Binary 验收
- [x] KP-01 操作码、状态、字段布局与限额冻结
- [x] KP-02 Rust codec，非法输入、集合和深度预算
- [x] KP-03 双向共用向量，Native 实跑
- [x] KP-04 服务端直接分派，移除 JSON 客户端和内部 HTTP
- [x] KP-05 Rust SDK、CLI，连接认证与恢复
- [x] KP-06 Kotlin Native SDK，互通与旧帧拒绝
- [x] KP-07 TCP CA、主机名、Pin 轮换、禁止降级
- [x] KP-08 真实单节点、三节点、重启、权限撤销和资源回收
- [x] KP-09 同负载比较字节数、分配、吞吐、P99/P999、RSS 和 FD
- [x] KP-10 Watch、指定版本分页、持久快照、配置监听及灾备

## 验收范围

勾选表示本地实现及 macOS 和 Linux ARM64 回归。50 个操作、120 个字段及 14 条共用向量由 Kotlin tools/check-protocol.py 核对。Rust 测试还覆盖嵌套总量、超限、非法协商及回复脱敏。Kotlin 交叉编译覆盖 Linux x64 与 ARM64。

- KP-08 使用临时数据目录和真实进程。覆盖撤权后禁止读取及推送、过期重订、原子发布冲突、同名实例重新注册、跨节点认领和切主。
- KP-09 逐轮结果见 [Koris 对照实验](https://github.com/privchat/Koris/blob/main/docs/benchmarks/kp09.md)。吞吐和延迟数据用于记录，不能据此保证写入或尾延迟提升。
- KP-10 历史标识由运维提供，服务端握手给出集群标识。切换历史需独立水位验证、授权和审计回调。Rust 和 Kotlin 本地缓存格式独立，不交换缓存文件。
- [x] Linux ARM64 原生互通及 Release 长稳，21 组各 8 轮，覆盖历史、缓存和分配栈。Valgrind 4 组退出检查通过。
- [x] 已发布 koris-protocol 0.1.0，Rust 消费端使用 crates.io 精确版本与校验和。Linux x64 运行 MSRV 和协议向量测试。

- [x] 定义复用 Status 的可选维护订阅、单向通知与连接代次边界。Rust 服务端与 Kotlin/Native 实例联调。
- [x] Rust 客户端提供同等订阅与路由选择能力。见 koris-client tests/live.rs maintenance_routes，含断连、拒绝旧引用、Watch 补读和显式租约认领。

- [x] RP-14 Reserve two Binary 1 status-8 diagnostics for direct pre-Raft refusal. Other capacity errors do not establish a write outcome.
