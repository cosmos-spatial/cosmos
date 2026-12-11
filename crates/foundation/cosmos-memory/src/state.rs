/// 构建期标记；单独持有它不能签发缓冲或可写权限。
pub struct Building;

/// 封存期标记；只禁止此版本继续修改，不代表结构或几何认证。
pub struct Frozen;
