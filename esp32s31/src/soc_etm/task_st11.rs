#[doc = "Register `TASK_ST11` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TASK_ST11` writer"]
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
    #[doc = "Bit 0 - Represents MODEM_task_g3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents CORDIC_task_cal_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn cordic_task_cal_start_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents ZERO_DET_task_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_task_start_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents SYSTIMER_task_cnt_upd0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn systimer_task_cnt_upd0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents SYSTIMER_task_cnt_upd1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn systimer_task_cnt_upd1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Represents MODEM_task_g3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_task_g3_st(&mut self) -> crate::BitWriter<'_, TASK_ST11_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents CORDIC_task_cal_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn cordic_task_cal_start_st(&mut self) -> crate::BitWriter<'_, TASK_ST11_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents ZERO_DET_task_start trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_task_start_st(&mut self) -> crate::BitWriter<'_, TASK_ST11_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents SYSTIMER_task_cnt_upd0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn systimer_task_cnt_upd0_st(&mut self) -> crate::BitWriter<'_, TASK_ST11_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents SYSTIMER_task_cnt_upd1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn systimer_task_cnt_upd1_st(&mut self) -> crate::BitWriter<'_, TASK_ST11_SPEC> {
        <crate::BitWriter<'_, TASK_ST11_SPEC>>::new(self, 4)
    }
}
#[doc = "`TASK_ST11` register"]
pub struct TASK_ST11_SPEC;
unsafe impl crate::RegisterSpec for TASK_ST11_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
