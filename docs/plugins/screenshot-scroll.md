# 长截图 / Scrolling capture

在截图设置中开启长截图，框选后点击工具栏「长截图」。准备与采集沿用同一个面板和窗口，不在第一次滚轮时新建控制窗口。开始滚动之前仍可移动、缩放选区；第一次滚轮或「自动向下滚动」开始采集后锁定范围。手动滚轮支持双向采集，回到已有内容时不会重复追加；开启自动下滚时，鼠标移入选区；鼠标移出选区即停止发送自动滚轮输入，页面停止后仍补齐最后的滚动内容。自动滚轮按小步长独立运行，不等待拼接、写盘或预览。遇到静止页面暂停，用户可继续手动操作。主工具栏通过拖动手柄移动，采集控制窗口通过标题栏拖动。

点击长截图后直接显示准备面板，仍可调整选框。采集控制窗口显示总像素尺寸、连续缩略预览，并提供自动下滚/暂停、完成截图、贴到桌面、识别文字、取消。点击「完成截图」或按 Esc 进入编辑。编辑复用普通截图的整套工具栏、文字编辑器和标注交互：矩形/椭圆及填充、三种箭头端点、线型、画笔、序号、文字字体/格式/旋转、马赛克，选中已有图形可移动、调整控制点、滚轮调整粗细及 Del 删除。普通滚轮浏览长图，Ctrl + 滚轮缩放；选中标注时普通滚轮调整标注。底部位置条可跳转长图位置。裁剪范围可移动并通过八个控制点调整，点击「应用裁剪」或按 Enter 后立即显示裁剪结果；保存、复制、贴图和识别使用相同的裁剪范围。「恢复完整图片」保留原图供再次编辑。

「贴到桌面」创建普通截图所用的独立置顶贴图窗口，成功后关闭编辑窗口；保留贴图原有的缩放、文字识别、翻译、保存及复制入口。「识别文字」以裁剪和打码之后的图片为源，正常字号按自然行逐段显示，可编辑和复制。未修改的原图直接交给原生识别，不先重复导出；同一内容的翻译复用识别结果并按自然段合并请求，最多两个并行请求。PNG 导出采用分块编码，无人为长度或滚动次数上限；实际能力仍受磁盘、硬件及 PNG 格式约束。页面变化、固定悬浮层或滚动太快导致重叠不足时暂停自动采集并提示回滚，不把不确定的帧拼进去。

关闭截图插件会停止捕获及短期滚轮/Esc 观察器；不采集时不持续截图，不预建长图窗口，不常驻录屏线程。单次采集只保留前后两个视口，长图保存在磁盘分块，编辑只绘制当前视口。录屏保留「开发中」。

长图贴到桌面之后，文字层和右键识别也复用带重叠的分段识别，保留原图坐标并去除分段边界处的重复行；不把整张长图先放大再挤进检测模型。普通小图维持原有的识别方式。

进度监听须先就绪再开始采集，启动完成后主动读取当前尺寸，避免漏掉首次事件导致预览停在原图。配准按有效像素汇总误差，排除少量固定彩色光晕；大块图片仍参与匹配。对重复段落的短重叠候选降低置信度，避免跳过正文。对齐失败的补帧窗口有期限，暂停后不持续空转。

进入采集时，同一截图 HWND 退出全屏并实际缩到面板矩形，不能只裁剪绘制区域：某些 Chromium 页面会把整屏窗口的包围框视为完全遮挡而停止重绘。原始截图坐标与比例在此期间保持不变；面板标题栏使用原生窗口拖动，下一次普通截图恢复全屏。

滚动采集期间，选框外保持压暗，框内保持原色。选框包含固定侧栏时，只拼接实际滚动区域；固定部分保留上下内容，中间新增的长度以背景填充，接缝避开文字。长截图按钮位于截图翻译之后。

Enable scrolling capture in screenshot settings, select an area and choose **Scrolling capture**. Resize or move the region before the first wheel event. Manual wheel works in both directions; previously captured content is not appended again. **Auto scroll down** pauses on an unchanged page. Drag the grip/title bar to move the toolbars.

The ready panel opens immediately while the selection is still adjustable. The secondary toolbar offers live dimensions, a continuous preview, automatic scrolling, **Finish capture**, pinning and OCR. Finish capture or Escape opens editing. The editor reuses the ordinary screenshot toolbar, inline text editor and annotation gestures, including shape fill, three arrowhead modes, line styles, pen, numbers, text fonts/formatting/rotation and mosaic. Select existing marks to move, resize, adjust stroke with the wheel or delete with Del. Crop selections can move and resize from eight handles. Apply crop or Enter immediately displays the result; save, copy, pin and OCR use that same area. Restore full image preserves the source for further editing. Ctrl + wheel zooms; the position slider navigates long images. OCR uses the cropped/redacted export and presents editable natural text lines. Images are stored as strips and PNG export streams bounded bands, without an artificial length/count cap. Hardware, disk space and image-format constraints still apply. Recording remains **In development**.

During collection, the outside of the selection stays dimmed. Fixed side panes keep their original upper and lower content with background inserted between them. The scrolling-capture button follows screenshot translation.


拼接在已对齐的重叠区衔接，优先选择靠近中间的页面空白行，避免微滚动把能放进单个视口的动态图片切成多个时间帧；找不到空白时才采用中间接缝。替换旧尾部或头部，固定页眉、页脚只保留在最终边缘。稀疏文字的空白和未变化部分同样参与校验，最终位移逐行确认，避免微小滚动误差累积。分块裁短后保留原始图块高度供缩略图采样，不靠预览尺寸推断源图坐标。缩放后的相邻图块共用整数像素边界，避免细缝。预览默认跟随新增内容，手动翻看时保留阅读位置；提交已绘制的预览后再处理最新进度，不能因持续收到进度而一直取消绘制。编辑底图只在视口改变时重绘，标注拖动同步合成缓存底图，不重新读取图块。

The same panel and native window stay visible from preparation into capture. Auto-scroll moves the pointer inside the selection and stops sending wheel input when it leaves. Small wheel steps run independently of matching, PNG writing and preview rendering. The seam prefers a page gap near the middle of the overlap to keep a viewport-sized animated image from one frame. Sticky headers and footers remain only at the final edges. Sparse text alignment also checks unchanged rows and whitespace to prevent cumulative pixel drift. Shared integer strip edges prevent fractional-zoom gaps. The preview follows new content unless manually scrolled away; completed preview frames are committed while newer updates wait. Live annotation gestures composite the cached viewport synchronously. OCR emits readable bands without first exporting an unchanged original, translation reuses recognition and batches paragraphs with two workers, and pinning creates the existing independent desktop image window.
