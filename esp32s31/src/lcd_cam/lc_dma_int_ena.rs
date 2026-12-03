#[doc = "Register `LC_DMA_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LC_DMA_INT_ENA` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - The enable bit for LCD frame end interrupt."]
    #[inline(always)]
    pub fn lcd_vsync_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The enable bit for lcd transfer end interrupt."]
    #[inline(always)]
    pub fn lcd_trans_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The enable bit for Camera frame end interrupt."]
    #[inline(always)]
    pub fn cam_vsync_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The enable bit for Camera line interrupt."]
    #[inline(always)]
    pub fn cam_hs_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The enable bit for LCD underrun interrupt"]
    #[inline(always)]
    pub fn lcd_underrun_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The enable bit for Camera overflow interrupt"]
    #[inline(always)]
    pub fn cam_overflow_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The enable bit for LCD frame end interrupt."]
    #[inline(always)]
    pub fn lcd_vsync_int_ena(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The enable bit for lcd transfer end interrupt."]
    #[inline(always)]
    pub fn lcd_trans_done_int_ena(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The enable bit for Camera frame end interrupt."]
    #[inline(always)]
    pub fn cam_vsync_int_ena(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The enable bit for Camera line interrupt."]
    #[inline(always)]
    pub fn cam_hs_int_ena(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The enable bit for LCD underrun interrupt"]
    #[inline(always)]
    pub fn lcd_underrun_int_ena(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The enable bit for Camera overflow interrupt"]
    #[inline(always)]
    pub fn cam_overflow_int_ena(&mut self) -> crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC> {
        <crate::BitWriter<'_, LC_DMA_INT_ENA_SPEC>>::new(self, 5)
    }
}
#[doc = "`LC_DMA_INT_ENA` register"]
pub struct LC_DMA_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for LC_DMA_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
