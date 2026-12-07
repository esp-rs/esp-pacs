#[doc = "Register `EVT_ST6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EVT_ST6` writer"]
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
    #[doc = "Bit 0 - Represents GDMA_evt_out_fifo_empty_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_empty_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents GDMA_evt_out_fifo_empty_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_empty_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents GDMA_evt_out_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents GDMA_evt_out_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents GDMA_evt_out_fifo_full_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents GDMA_evt_out_fifo_full_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents GDMA_evt_out_fifo_full_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch4_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents PMU_evt_sleep_weekup trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pmu_evt_sleep_weekup_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents MODEM_evt_g0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g0_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Represents MODEM_evt_g1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g1_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Represents MODEM_evt_g2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g2_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Represents MODEM_evt_g3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g3_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Represents ZERO_DET_evt_channel_1_pos trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_1_pos_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Represents ZERO_DET_evt_channel_2_pos trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_2_pos_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents ZERO_DET_evt_channel_3_pos trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_3_pos_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents ZERO_DET_evt_channel_1_neg trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_1_neg_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Represents ZERO_DET_evt_channel_2_neg trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_2_neg_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Represents ZERO_DET_evt_channel_3_neg trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_3_neg_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Represents GDMA_evt_out_fifo_empty_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_empty_ch3_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Represents GDMA_evt_out_fifo_empty_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_empty_ch4_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Represents GDMA_evt_out_fifo_full_ch0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch0_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Represents GDMA_evt_out_fifo_full_ch1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch1_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Represents GDMA_evt_out_fifo_full_ch2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch2_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Represents GDMA_evt_out_fifo_full_ch3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch3_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Represents GDMA_evt_out_fifo_full_ch4 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn gdma_evt_out_fifo_full_ch4_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Represents PMU_evt_sleep_weekup trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn pmu_evt_sleep_weekup_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Represents MODEM_evt_g0 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g0_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Represents MODEM_evt_g1 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g1_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Represents MODEM_evt_g2 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g2_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Represents MODEM_evt_g3 trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn modem_evt_g3_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Represents ZERO_DET_evt_channel_1_pos trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_1_pos_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Represents ZERO_DET_evt_channel_2_pos trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_2_pos_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Represents ZERO_DET_evt_channel_3_pos trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_3_pos_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Represents ZERO_DET_evt_channel_1_neg trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_1_neg_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Represents ZERO_DET_evt_channel_2_neg trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_2_neg_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Represents ZERO_DET_evt_channel_3_neg trigger status.\\\\0: Not triggered\\\\1: Triggered"]
    #[inline(always)]
    pub fn zero_det_evt_channel_3_neg_st(&mut self) -> crate::BitWriter<'_, EVT_ST6_SPEC> {
        <crate::BitWriter<'_, EVT_ST6_SPEC>>::new(self, 17)
    }
}
#[doc = "`EVT_ST6` register"]
pub struct EVT_ST6_SPEC;
unsafe impl crate::RegisterSpec for EVT_ST6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
