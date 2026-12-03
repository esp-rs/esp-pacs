#[doc = "Register `SEL_AG_SW_RECORD_STOP_CLR` writer"]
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
    #[doc = "Bit 0 - SW use to clear event log function stop, record new transaction from now"]
    #[inline(always)]
    pub fn sel_ag0_sw_record_stop_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - SW use to clear event log function stop, record new transaction from now"]
    #[inline(always)]
    pub fn sel_ag1_sw_record_stop_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - SW use to clear event log function stop, record new transaction from now"]
    #[inline(always)]
    pub fn sel_ag2_sw_record_stop_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - SW use to clear event log function stop, record new transaction from now"]
    #[inline(always)]
    pub fn sel_ag3_sw_record_stop_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - SW use to clear event log function stop, record new transaction from now"]
    #[inline(always)]
    pub fn sel_ag4_sw_record_stop_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - SW use to clear event log function stop, record new transaction from now"]
    #[inline(always)]
    pub fn sel_ag5_sw_record_stop_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - SW use to clear event log function stop, record new transaction from now"]
    #[inline(always)]
    pub fn sel_ag6_sw_record_stop_clr(
        &mut self,
    ) -> crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC> {
        <crate::BitWriter<'_, SEL_AG_SW_RECORD_STOP_CLR_SPEC>>::new(self, 6)
    }
}
#[doc = "`SEL_AG_SW_RECORD_STOP_CLR` register"]
pub struct SEL_AG_SW_RECORD_STOP_CLR_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG_SW_RECORD_STOP_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
