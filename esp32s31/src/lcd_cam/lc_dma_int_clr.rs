#[doc = "Register `LC_DMA_INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The clear bit for LCD frame end interrupt."]
    #[inline(always)]
    pub fn lcd_vsync_int_clr(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The clear bit for lcd transfer end interrupt."]
    #[inline(always)]
    pub fn lcd_trans_done_int_clr(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The clear bit for Camera frame end interrupt."]
    #[inline(always)]
    pub fn cam_vsync_int_clr(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The clear bit for Camera line interrupt."]
    #[inline(always)]
    pub fn cam_hs_int_clr(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The clear bit for LCD underrun interrupt"]
    #[inline(always)]
    pub fn lcd_underrun_int_clr(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The clear bit for Camera overflow interrupt"]
    #[inline(always)]
    pub fn cam_overflow_int_clr(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_CLR_SPEC>>::new(self, 5)
    }
}
#[doc = "`LC_DMA_INT_CLR` register"]
pub struct LC_DMA_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for LC_DMA_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
