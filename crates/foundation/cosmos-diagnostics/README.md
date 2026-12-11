# cosmos-diagnostics

当前Experimental实现包含有限自持事实、固定UTF-8记录形成及safe终止事实报告，并保留预形成字节的unsafe具名动态Release UCRT后端。支持 `x86_64-pc-windows-msvc`，拒绝其他target和 `crt-static`；2026-11-07已通过原定义完整实际映射和新独立完整终审，全部发现项关闭，见共享机制任务包§20。生产正常依赖仅core和cosmos-foundation，Runtime只用于验证。

`form_failure_record` 只借出成功前缀，`report_terminal_failure` 自行形成记录后至多调用一次后端。原Error及必要清理仍由真实终止消费者保持，事实真实性和最终边界一次调用是提供者职责。safe事实调用者不承担隐藏FILE/全局缓冲的证明责任。unsafe低层的真正Safety包括CRT/appstate、对象/缓冲/同步I/O关联寿命、范围、别名和上下文共同不变量；稳定new-mode=0、兼容UTF-8窄binary及配置稳定另列输出/恢复支持。CRT可按合同调用宿主处理器，库不注册或主动引入回调；单次query=0不证明全期支持条件。

| 路径 | 职责与消费者 |
|---|---|
| `src/stderr_outcome.rs` | 固定终态枚举；后端及显式 unsafe 调用者消费 |
| `src/ucrt/{ffi,api}.rs` | 八个 SDK ABI 与私有静态适配；worker/guard 消费 |
| `src/ucrt/{write,locked}.rs` | 门禁、同流一次写/条件刷/普通退出解锁；八ABI行为保持，仅按已批责任分类精化注释 |
| `src/cost/{arithmetic,standard,frames,query}.rs` | 严格 None 传播、Rust1.99.1 标准链、全部 H/Q；仅 const 组合 |
| `src/facts/`、四返回枚举 | 仅整数、枚举及原Error的有限自持事实；不读取Runtime或业务对象 |
| `src/record/{storage,bytes,decimal,line,append}.rs` | 唯一128行暂存、20位十进制和受检完整行追加 |
| `src/record/{text,text_labels,text_values}.rs` | 结构、标签和闭合映射文字单源；完整len费用只在const求值 |
| `src/record/mapping_{location,context,error}.rs` | 定位、补充事实、原Error的穷尽静态映射 |
| `src/record/core.rs`、`context*.rs` | 必须核心及四独立补充组；context.rs只维护Input/Resource共用整数复制叶 |
| `src/record/form.rs`、`src/terminal.rs` | 同缓冲详细/一次简化、安全前缀及safe终止事实报告的三个unsafe传播点 |
| `src/cost/record_{frames,standard,query}.rs` | 实际H、u8标准链与严格DAG；两个公开查询只返回const固定值 |
| `src/contract/`、`src/cost/record_contract*` | 固定替身、形成边界、独立u128完整H/Q/静态文字参考；仅验证配置 |
| `tests/ucrt_process/` | harness=false 父子协议、CRT 设置/IAT helper、真实资源宿主及五场景；仅验证设施 |
| `tests/terminal_process*` | 一个新safe报告真实场景，两配置、真实账目与子存活时的刷新核验 |

控制流为 empty→query→get_errno→set_errno(saved)→iob2→lock→一次 write→仅完整写才一次 flush→unlock。任何非完整写返回（包括纯替身 len+1）均不刷，不补写、重试或转目的地；门禁失败停止本条。guard 私有且不能跨线程移动，Drop 只同流解锁。

费用按完整源码对象和最深串行子链计算，不以优化省槽。借用记录另计一次 B，CRT 内部共享成本属于规范05的具名平台边界，机器栈/ABI/spill 仍另核。真实验证宿主使用唯一 ResourceLedger，无动态输出块、无无用 owner；原 Error 三字段完整保持。

2048/128/20 字节数组保持。既有长记录组合的详细输出为 1885 字节，形成所需容量为 1923 字节；容量 1922 时，按固定顺序省略最后的发布行，形成 1874 字节的截断记录。点集坐标诊断加入后，最长触发组的两轴取 `i64::MIN`，允许绝对值取 `u64::MAX`，共 216 字节。与其余最长组组合，详细输出为 1957 字节，所需容量 1995 字节；容量 1994 时输出 1946 字节。使用有符号结果位置的同组记录分别为 1950、1988 和 1939 字节。原 RationalNormalize 四容量 1850/818/702/701 样例保持。未知、不适用和已知零分别形成；完整整数十进制保持符号与所有数位。

点集诊断的文字覆盖为 4998 字节，完整形成报价为 6750 字节，终止报告报价为 8865 字节。有符号位置及坐标复用定界行缓存和十进制叶；独立参考核对新增调用与静态文字。

`failure_record_control_cost` 不含调用者输出存储及Facts本体；`terminal_failure_report_control_cost` 包含内部2048数组，Facts本体仍由调用者计。完整静态文字外层计一次。实际父槽映射位于record_frames对应函数注释，独立参考另列类型和u128算式。新增匹配槽已补：append_bytes的Some(end)/Ok(value)、decimal的Some(next)/Some(prefix)、append_required的前缀绑定、详细形成四Ok/七Err绑定、Resource两臂各自状态/时点，以及Trigger九NumberFact匹配。真实宿主另计三Err Error、Ok u64和Ok ResourceLedger完整绑定，不按就地优化减账。

本机制的具名完成不代三个最终消费者的事实来源、清理/发布、完整入口E0或机器栈。

2026-11-07首次 `green-20261101-a/initial` 实际布局：Facts336、Input112、Resource96、NumberFact16、Cursor32、Line136字节。完整独参一致，L_text4668、Q_form1744/C_form6412、Q_report3859/C_report8527；查询运行时只返回固定Option。验证宿主H1222、静态9749、Runtime703、E10452；B=0仍完整计事实本体和Resource右值。Debug/Release各13个新单元及一个真实场景通过，1885/1923、1922→1874和原四容量实测通过；原始逐槽H/Q与双流见脚本证据目录。存在三条非阻断编译告警（两处p别名命名、一处未用ErrorStage导入），未做格式治理或无变重复验证。

诊断在区分正常取消和其他失败时分别读取原始错误码与清理错误码。两者始终保留各自的含义，诊断准备失败无法替代实际业务错误。
