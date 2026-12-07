#[doc = "Register `SAR_COCPU_INT_ENA_W1TC` writer"]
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
    #[doc = "Bit 0 - Clear int enable of touch done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_done_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Clear int enable of from touch inactive"]
    #[inline(always)]
    pub fn sar_cocpu_touch_inactive_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Clear int enable of touch active"]
    #[inline(always)]
    pub fn sar_cocpu_touch_active_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Clear int enable of from saradc1"]
    #[inline(always)]
    pub fn sar_cocpu_saradc1_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Clear int enable of from saradc2"]
    #[inline(always)]
    pub fn sar_cocpu_saradc2_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Clear int enable of tsens"]
    #[inline(always)]
    pub fn sar_cocpu_tsens_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Clear int enable of start"]
    #[inline(always)]
    pub fn sar_cocpu_start_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Clear int enable of software"]
    #[inline(always)]
    pub fn sar_cocpu_sw_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Clear int enable of super watch dog"]
    #[inline(always)]
    pub fn sar_cocpu_swd_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Clear int enable of timeout done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_timeout_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Clear int enable of approach loop done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_approach_loop_done_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Clear int enable of touch scan done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_scan_done_int_ena_w1tc(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_W1TC_SPEC>>::new(self, 11)
    }
}
#[doc = "`SAR_COCPU_INT_ENA_W1TC` register"]
pub struct SAR_COCPU_INT_ENA_W1TC_SPEC;
unsafe impl crate::RegisterSpec for SAR_COCPU_INT_ENA_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
