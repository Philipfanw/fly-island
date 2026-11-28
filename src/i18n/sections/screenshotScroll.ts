export type ScrollText = {
  title:string; arm:string; ready:string; drag:string; automatic:string; pause:string; edit:string;
  finish:string; cancel:string; end:string; overlap:string; crop:string; resetCrop:string; applyCrop:string;
  pin:string; ocr:string; save:string; copy:string; busy:string; zoom:string; close:string; undo:string;
  width:string; color:string; fill:string; fontSize:string; text:string; cropHint:string;
  pointerPaused:string; finishHint:string; back:string; prepare:string;
};
export const zhCN:ScrollText={
  title:"长截图",arm:"长截图",ready:"可先调整选框；在框内滚动鼠标滚轮开始采集，随后锁定范围。支持向上、向下滚动。",
  drag:"拖动工具栏",automatic:"自动向下滚动",pause:"暂停自动滚动",edit:"图片编辑",finish:"完成截图",cancel:"取消",
  pointerPaused:"鼠标已离开选区，自动滚动已停止。",
  finishHint:"完成后可裁剪、标记或保存图片。",back:"返回普通截图",prepare:"准备长截图",
  end:"页面暂时无变化，已暂停自动滚动；仍可手动滚动。",overlap:"未能可靠对齐，请向反方向慢慢回滚一点，再继续。",
  crop:"裁剪",resetCrop:"恢复完整图片",applyCrop:"应用裁剪",pin:"贴到桌面",ocr:"识别文字",save:"保存 PNG",copy:"复制文字",
  busy:"处理中…",zoom:"缩放",close:"关闭",undo:"撤销",width:"粗细",color:"颜色",fill:"填充",fontSize:"字号",text:"输入文字",
  cropHint:"拖出保留范围；拖动框内移动，拖动八个控制点调整。点击“应用裁剪”或按 Enter 确认。Ctrl + 滚轮缩放。",
};
export const en:ScrollText={
  title:"Scrolling capture",arm:"Scrolling capture",ready:"Adjust the selection first. Scroll inside it to start and lock the area. Both scroll directions are supported.",
  drag:"Drag toolbar",automatic:"Auto scroll down",pause:"Pause auto scroll",edit:"Edit image",finish:"Finish capture",cancel:"Cancel",
  pointerPaused:"Pointer left the selection. Automatic scrolling stopped.",
  finishHint:"Finish to crop, annotate or save the image.",back:"Back to screenshot",prepare:"Prepare scrolling capture",
  end:"No page movement detected. Auto scroll paused; manual scrolling is still available.",overlap:"Could not align reliably. Slowly scroll back a little, then continue.",
  crop:"Crop",resetCrop:"Restore full image",applyCrop:"Apply crop",pin:"Pin to desktop",ocr:"Recognize text",save:"Save PNG",copy:"Copy text",
  busy:"Working…",zoom:"Zoom",close:"Close",undo:"Undo",width:"Stroke",color:"Color",fill:"Fill",fontSize:"Font size",text:"Enter text",
  cropHint:"Drag to select an area. Move it from inside or resize its eight handles. Apply crop or press Enter to confirm. Ctrl + wheel zooms.",
};
