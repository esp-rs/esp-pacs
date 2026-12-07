#[doc = "Register `SAR_COCPU_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_COCPU_INT_ENA` writer"]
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
    #[doc = "Bit 0 - int enable of touch done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - int enable of from touch inactive"]
    #[inline(always)]
    pub fn sar_cocpu_touch_inactive_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - int enable of touch active"]
    #[inline(always)]
    pub fn sar_cocpu_touch_active_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - int enable of from saradc1"]
    #[inline(always)]
    pub fn sar_cocpu_saradc1_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - int enable of from saradc2"]
    #[inline(always)]
    pub fn sar_cocpu_saradc2_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - int enable of tsens"]
    #[inline(always)]
    pub fn sar_cocpu_tsens_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - int enable of start"]
    #[inline(always)]
    pub fn sar_cocpu_start_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - int enable of software"]
    #[inline(always)]
    pub fn sar_cocpu_sw_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - int enable of super watch dog"]
    #[inline(always)]
    pub fn sar_cocpu_swd_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - int enable of timeout done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_timeout_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - int enable of approach loop done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_approach_loop_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - int enable of touch scan done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_scan_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - int enable of touch done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_done_int_ena(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - int enable of from touch inactive"]
    #[inline(always)]
    pub fn sar_cocpu_touch_inactive_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - int enable of touch active"]
    #[inline(always)]
    pub fn sar_cocpu_touch_active_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - int enable of from saradc1"]
    #[inline(always)]
    pub fn sar_cocpu_saradc1_int_ena(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - int enable of from saradc2"]
    #[inline(always)]
    pub fn sar_cocpu_saradc2_int_ena(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - int enable of tsens"]
    #[inline(always)]
    pub fn sar_cocpu_tsens_int_ena(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - int enable of start"]
    #[inline(always)]
    pub fn sar_cocpu_start_int_ena(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - int enable of software"]
    #[inline(always)]
    pub fn sar_cocpu_sw_int_ena(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - int enable of super watch dog"]
    #[inline(always)]
    pub fn sar_cocpu_swd_int_ena(&mut self) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - int enable of timeout done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_timeout_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - int enable of approach loop done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_approach_loop_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - int enable of touch scan done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_scan_done_int_ena(
        &mut self,
    ) -> crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC> {
        <crate::BitWriter<'_, SAR_COCPU_INT_ENA_SPEC>>::new(self, 11)
    }
}
#[doc = "`SAR_COCPU_INT_ENA` register"]
pub struct SAR_COCPU_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for SAR_COCPU_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
