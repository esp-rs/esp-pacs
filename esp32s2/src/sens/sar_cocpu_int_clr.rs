#[doc = "Register `SAR_COCPU_INT_CLR` writer"]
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
    #[doc = "Bit 0 - TOUCH_DONE_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_touch_done_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - TOUCH_INACTIVE_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_touch_inactive_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - TOUCH_ACTIVE_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_touch_active_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - SARADC1_DONE_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_saradc1_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - SARADC2_DONE_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_saradc2_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - TSENS_DONE_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_tsens_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - RISCV_START_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_start_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - SW_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_sw_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - SWD_INT interrupt clear bit"]
    #[inline(always)]
    pub fn cocpu_swd_int_clr(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_CLR_SPEC>>::new(self, 8)
    }
}
#[doc = "`SAR_COCPU_INT_CLR` register"]
pub struct SAR_COCPU_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for SAR_COCPU_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
