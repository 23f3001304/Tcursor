use crate::shoot::page::thing::Sort;
use windows::core::BSTR;
use windows::Win32::UI::Accessibility::*;

pub fn words(w: windows::core::Result<BSTR>) -> String {
    w.map(|w| w.to_string().trim().to_string())
        .unwrap_or_default()
}

#[allow(non_upper_case_globals)]
pub fn sort(kind: UIA_CONTROLTYPE_ID) -> Option<Sort> {
    Some(match kind {
        UIA_ButtonControlTypeId
        | UIA_ComboBoxControlTypeId
        | UIA_DataItemControlTypeId
        | UIA_HeaderItemControlTypeId
        | UIA_ListItemControlTypeId
        | UIA_MenuItemControlTypeId
        | UIA_SplitButtonControlTypeId
        | UIA_TabItemControlTypeId
        | UIA_TreeItemControlTypeId => Sort::Button,
        UIA_HyperlinkControlTypeId => Sort::Link,
        UIA_EditControlTypeId | UIA_DocumentControlTypeId | UIA_SpinnerControlTypeId => Sort::Field,
        UIA_CheckBoxControlTypeId | UIA_RadioButtonControlTypeId => Sort::Check,
        UIA_ImageControlTypeId => Sort::Picture,
        UIA_TextControlTypeId => Sort::Words,
        UIA_ScrollBarControlTypeId | UIA_ThumbControlTypeId | UIA_SeparatorControlTypeId => {
            return None
        }
        _ => Sort::Part,
    })
}

// Whether something is only hidden because the window has to be scrolled to it. The rest that Windows calls
// hidden lies in a closed menu or behind another tab.
pub fn rolled_out([_, y, _, h]: [f32; 4], [_, top, _, tall]: [f32; 4]) -> bool {
    y + h <= top || y >= top + tall
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_can_be_scrolled_to_is_not_what_lies_behind_a_tab() {
        let window = [100.0, 200.0, 800.0, 600.0];
        assert!(rolled_out([120.0, 900.0, 100.0, 30.0], window));
        assert!(rolled_out([120.0, 100.0, 100.0, 30.0], window));
        assert!(!rolled_out([120.0, 400.0, 100.0, 30.0], window));
    }
}
