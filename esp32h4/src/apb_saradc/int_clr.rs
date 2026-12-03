#[doc = "Register `INT_CLR` writer"]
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
    #[doc = "Bit 25 - saradc tsens interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_tsens_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - saradc thres1 low interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres1_low_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - saradc thres0 low interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres0_low_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - saradc thres1 high interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres1_high_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - saradc thres0 high interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc_thres0_high_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - saradc2 done interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc2_done_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - saradc1 done interrupt clear"]
    #[inline(always)]
    pub fn apb_saradc1_done_int_clr(&mut self) -> crate::BitWriter<'_, INT_CLR_SPEC> {
        <crate::BitWriter<'_, INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`INT_CLR` register"]
pub struct INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
