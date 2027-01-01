# 字体说明

## 标题与标签：Instrument Sans

- 标题和小标签使用 **Instrument Sans**，英文采用自然大小写。标题通常为 500 字重，字距约 -0.02em；小标签使用较小字号和正常字距。
- 2027 年 1 月 1 日，用户否决了此前的大写衬线标题和大写衬线标签。全系统不再将衬线体用于大写标题或标签。
- 文件：Instrument-Sans/InstrumentSans_wdth-wght.ttf（可变字体），SIL Open Font License 1.1，见 Instrument-Sans/OFL.txt。
- 字体对比参考：`../02-style-tile/title-fonts.png`，最终选定其中的 02 · Instrument Sans。其余候选字体未随包提供。

## 首选正文字体：NType 82 Regular

- 正文、表单和常规控件使用窄身衬线 **NType 82 Regular**。
- NType 82 是 **Nothing 的专有字体**，仅可用于个人实验。其许可不允许向第三方分发，因此本包不包含 NType 82 或任何其他 Nothing 字体文件。
- 如果你拥有合法授权并已在本机安装 NType 82，HTML 源文件会尝试调用本机字体；否则自动使用 **Libre Caslon Condensed**。
- 公开或商业用途请使用 Libre Caslon Condensed。在 Figma 中切换字体时，请重新检查文字的换行和间距。

## 其他随包提供的字体

- **Doto**：Doto/Doto.ttf，SIL Open Font License 1.1，见 Doto/OFL.txt。用于最重要的入口、强调标题和大数字。时间中的冒号使用两个干净的圆点。quiet 模式下，这些强调标题改用自然大小写的 Instrument Sans。
- **Libre Caslon Condensed**：Libre-Caslon-Condensed/，包含 400 和 500 字重，SIL Open Font License 1.1，见同目录 OFL.txt。

## 简体中文

以下中文字体均为 SIL Open Font License 1.1，请自行下载安装：

- 正文：**Noto Serif CJK SC**，https://github.com/notofonts/noto-cjk/tree/main/Serif 或 https://fonts.google.com/noto/specimen/Noto+Serif+SC
- 标题和标签：**Noto Sans CJK SC**，https://github.com/notofonts/noto-cjk/tree/main/Sans 或 https://fonts.google.com/noto/specimen/Noto+Sans+SC ；未安装时回退到 Noto Serif CJK SC。

不使用等宽字体。
