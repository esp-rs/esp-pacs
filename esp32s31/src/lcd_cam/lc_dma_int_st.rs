#[doc = "Register `LC_DMA_INT_ST` reader"]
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
    #[doc = "Bit 0 - The status bit for LCD frame end interrupt."]
    #[inline(always)]
    pub fn lcd_vsync_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The status bit for lcd transfer end interrupt."]
    #[inline(always)]
    pub fn lcd_trans_done_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The status bit for Camera frame end interrupt."]
    #[inline(always)]
    pub fn cam_vsync_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The status bit for Camera transfer end interrupt."]
    #[inline(always)]
    pub fn cam_hs_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The status bit for LCD underrun interrupt"]
    #[inline(always)]
    pub fn lcd_underrun_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The status bit for Camera overflow interrupt"]
    #[inline(always)]
    pub fn cam_overflow_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
#[doc = "`LC_DMA_INT_ST` register"]
pub struct LC_DMA_INT_ST_SPEC;
unsafe impl crate::RegisterSpec for LC_DMA_INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
