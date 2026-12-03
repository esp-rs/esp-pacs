#[doc = "Register `DEBUG_INFO1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Represents fme_ctrl module FSM info."]
    #[inline(always)]
    pub fn fme_ctrl_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:4 - Represents deci_calc module's FSM info. DEV use only."]
    #[inline(always)]
    pub fn deci_calc_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 5:7 - Represents db module FSM info."]
    #[inline(always)]
    pub fn db_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bits 8:11 - Represents cavlc module enc FSM info."]
    #[inline(always)]
    pub fn cavlc_enc_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Represents cavlc module scan FSM info."]
    #[inline(always)]
    pub fn cavlc_scan_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:17 - Represents cavlc module ctrl FSM info."]
    #[inline(always)]
    pub fn cavlc_ctrl_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
#[doc = "`DEBUG_INFO1` register"]
pub struct DEBUG_INFO1_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_INFO1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
