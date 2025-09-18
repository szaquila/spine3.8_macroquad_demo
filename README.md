# MacroQuad Spine 渲染演示

一个使用 MacroQuad 和 Rusty Spine 的简洁 Spine 动画渲染演示。

## 功能特性

- 使用 MacroQuad 进行简单渲染
- 集成 Rusty Spine 运行时
- 简洁的 API 设计
- 支持基本的 Spine 动画播放

## 安装依赖

```bash
cargo build
```

## 使用方法

1. 将 Spine 动画文件放入 `assets/` 目录：
   - `.atlas` 文件
   - `.json` 文件
   - `.skel` 文件 (二进制格式)
   - 对应的纹理文件

2. 修改 `src/main.rs` 中的文件路径

3. 运行程序：
```bash
cargo run
```

## 示例文件结构

```
assets/
  export/spineboy-pma.atlas
  export/spineboy-pro.json
  export/spineboy-pro.skel
  export/spineboy-pma.png
```

## 从官方获取示例文件

可以从 Spine 官方运行时示例中获取测试文件：
https://github.com/EsotericSoftware/spine-runtimes/tree/master/spine-ts/spine-core/example/assets

## 许可证

MIT
