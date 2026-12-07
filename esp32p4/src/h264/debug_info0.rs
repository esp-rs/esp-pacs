#[doc = "Register `DEBUG_INFO0` reader"]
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
    #[doc = "Bits 0:3 - Represents top_ctrl_inter module FSM info."]
    #[inline(always)]
    pub fn top_ctrl_inter_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:6 - Represents top_ctrl_intra module FSM info."]
    #[inline(always)]
    pub fn top_ctrl_intra_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 7:9 - Represents p_i_cmp module FSM info."]
    #[inline(always)]
    pub fn p_i_cmp_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bits 10:12 - Represents mvd module FSM info."]
    #[inline(always)]
    pub fn mvd_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 7) as u8)
    }
    #[doc = "Bit 13 - Represents mc_chroma_ip module FSM info."]
    #[inline(always)]
    pub fn mc_chroma_ip_debug_state(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:17 - Represents intra_16x16_chroma_ctrl module FSM info."]
    #[inline(always)]
    pub fn intra_16x16_chroma_ctrl_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x0f) as u8)
    }
    #[doc = "Bits 18:21 - Represents intra_4x4_ctrl module FSM info."]
    #[inline(always)]
    pub fn intra_4x4_ctrl_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x0f) as u8)
    }
    #[doc = "Bits 22:24 - Represents intra_top_ctrl module FSM info."]
    #[inline(always)]
    pub fn intra_top_ctrl_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - Represents ime_ctrl module FSM info."]
    #[inline(always)]
    pub fn ime_ctrl_debug_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
}
#[doc = "`DEBUG_INFO0` register"]
pub struct DEBUG_INFO0_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_INFO0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
