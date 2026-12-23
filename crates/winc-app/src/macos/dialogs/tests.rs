//! `dialogs` 的测试：核对菜单纵坐标的计算在屏幕底部、顶部、贴边和菜单比屏幕还高时都能让菜单
//! 完整显示或有滚动空间，不依赖真实的 `NSMenu`。

use super::*;

/// 主屏幕的可见区域（去掉顶部菜单栏和底部程序坞），与 `NSScreen.visibleFrame` 的坐标系一致。
fn visible() -> CGRect {
    CGRect::new(CGPoint::new(0.0, 77.0), CGSize::new(1920.0, 978.0))
}

#[test]
fn menu_keeps_anchor_when_it_fits_below() {
    assert_eq!(menu_anchor_y(800.0, 300.0, visible()), 800.0);
    // 下方刚好放进整张菜单（加上安全间距）。
    assert_eq!(menu_anchor_y(530.0, 450.0, visible()), 530.0);
}

#[test]
fn menu_flips_above_when_it_does_not_fit_below() {
    // 下方空间明显不够时翻到定位点上方，菜单底边贴着原定位点。
    assert_eq!(menu_anchor_y(150.0, 300.0, visible()), 450.0);
    // 下方只差几点的边界（系统默认会在这里把菜单压矮并显示滚动箭头）。
    assert_eq!(menu_anchor_y(527.0, 450.0, visible()), 977.0);
}

#[test]
fn menu_slides_into_view_when_neither_direction_fits() {
    // 菜单本身放得下，但定位点上下两侧都不够：移到可见区域顶部，仍完整显示。
    let y = menu_anchor_y(500.0, 900.0, visible());
    assert_eq!(y, 1042.0);
    let top = visible().origin.y + visible().size.height - MENU_SCREEN_MARGIN;
    assert_eq!(y + MENU_FRAME_TOP, top);
}

#[test]
fn menu_taller_than_screen_pins_to_top_of_visible_frame() {
    // 比整个可见区域还高：贴住顶部，由系统按全屏可用高度压缩并可滚动。
    assert_eq!(menu_anchor_y(500.0, 2000.0, visible()), 1042.0);
}

#[test]
fn menu_position_handles_negative_screen_origins() {
    // 副屏可以位于主屏下方，纵坐标为负。
    let screen = CGRect::new(CGPoint::new(0.0, -1080.0), CGSize::new(1920.0, 1080.0));
    assert_eq!(menu_anchor_y(-100.0, 300.0, screen), -100.0);
    assert_eq!(menu_anchor_y(-1050.0, 300.0, screen), -750.0);
}
