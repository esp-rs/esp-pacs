#[doc = "Register `TASK_ST11_CLR` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to clear MODEM_task_g3 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn modem_task_g3_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST11_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to clear CORDIC_task_cal_start trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn cordic_task_cal_start_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST11_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to clear ZERO_DET_task_start trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn zero_det_task_start_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST11_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to clear SYSTIMER_task_cnt_upd0 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn systimer_task_cnt_upd0_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST11_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to clear SYSTIMER_task_cnt_upd1 trigger status.\\\\0: Invalid, No effect\\\\1: Clear"]
    #[inline(always)]
    pub fn systimer_task_cnt_upd1_st_clr(&mut self) -> crate::BitWriter<'_, TASK_ST11_CLR_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_CLR_SPEC>>::new(self, 4)
    }
}
#[doc = "`TASK_ST11_CLR` register"]
pub struct TASK_ST11_CLR_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST11_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
