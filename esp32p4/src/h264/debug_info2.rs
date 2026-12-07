#[doc = "Register `DEBUG_INFO2` reader"]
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
    #[doc = "Bit 0 - Represents p rate ctrl done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_rc_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents p p_i_cmp done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_p_i_cmp_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents p mv merge done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_mv_merge_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents p move origin done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_move_ori_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents p mc done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_mc_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents p ime done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_ime_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents p get origin done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_get_ori_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents p fme done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_fme_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents p fetch done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_fetch_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents p deblocking done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_db_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents p bitstream buffer done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn p_bs_buf_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents dma move 2 ref mb line done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn ref_move_2mb_line_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents I p_i_cmp done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn i_p_i_cmp_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents I move origin done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn i_move_ori_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents I get origin done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn i_get_ori_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents I encoder done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn i_ec_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Represents I deblocking done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn i_db_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents I bitstream buffer done status.\\\\0: not done\\\\1: done."]
    #[inline(always)]
    pub fn i_bs_buf_done_debug_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
#[doc = "`DEBUG_INFO2` register"]
pub struct DEBUG_INFO2_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_INFO2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
