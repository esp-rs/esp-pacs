#[doc = "Register `IN_INT_RAW_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_INT_RAW_CH%s` writer"]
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
    #[doc = "Bit 0 - The raw interrupt bit turns to high level when the last data pointed by one inlink descriptor has been transmitted to peripherals for Rx channel 0."]
    #[inline(always)]
    pub fn in_done_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw interrupt bit turns to high level when the last data pointed by one inlink descriptor has been received and no data error is detected for Rx channel 0."]
    #[inline(always)]
    pub fn in_suc_eof_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The raw interrupt bit turns to high level when the last data pointed by one inlink descriptor has been received and data error is detected"]
    #[inline(always)]
    pub fn in_err_eof_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The raw interrupt bit turns to high level when detecting inlink descriptor error, including owner error, the second and third word error of inlink descriptor for Rx channel 0."]
    #[inline(always)]
    pub fn in_dscr_err_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The raw interrupt bit turns to high level when fifo of Rx channel is overflow."]
    #[inline(always)]
    pub fn infifo_ovf_l1_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The raw interrupt bit turns to high level when fifo of Rx channel is underflow."]
    #[inline(always)]
    pub fn infifo_udf_l1_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The raw interrupt bit turns to high level when fifo of Rx channel is overflow."]
    #[inline(always)]
    pub fn infifo_ovf_l2_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The raw interrupt bit turns to high level when fifo of Rx channel is underflow."]
    #[inline(always)]
    pub fn infifo_udf_l2_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The raw interrupt bit turns to high level when fifo of Rx channel is overflow."]
    #[inline(always)]
    pub fn infifo_ovf_l3_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The raw interrupt bit turns to high level when fifo of Rx channel is underflow."]
    #[inline(always)]
    pub fn infifo_udf_l3_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The raw interrupt bit turns to high level when the last descriptor is done but fifo also remain data."]
    #[inline(always)]
    pub fn in_dscr_empty_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The raw interrupt bit turns to high level when reorder fifo is overflow."]
    #[inline(always)]
    pub fn infifo_ro_ovf_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - The raw interrupt bit turns to high level when reorder fifo is underflow."]
    #[inline(always)]
    pub fn infifo_ro_udf_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - The raw interrupt bit turns to high level when dscr ready task fifo is overflow."]
    #[inline(always)]
    pub fn in_dscr_task_ovf_ch_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The raw interrupt bit turns to high level when the last data pointed by one inlink descriptor has been transmitted to peripherals for Rx channel 0."]
    #[inline(always)]
    pub fn in_done_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The raw interrupt bit turns to high level when the last data pointed by one inlink descriptor has been received and no data error is detected for Rx channel 0."]
    #[inline(always)]
    pub fn in_suc_eof_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The raw interrupt bit turns to high level when the last data pointed by one inlink descriptor has been received and data error is detected"]
    #[inline(always)]
    pub fn in_err_eof_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The raw interrupt bit turns to high level when detecting inlink descriptor error, including owner error, the second and third word error of inlink descriptor for Rx channel 0."]
    #[inline(always)]
    pub fn in_dscr_err_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The raw interrupt bit turns to high level when fifo of Rx channel is overflow."]
    #[inline(always)]
    pub fn infifo_ovf_l1_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The raw interrupt bit turns to high level when fifo of Rx channel is underflow."]
    #[inline(always)]
    pub fn infifo_udf_l1_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The raw interrupt bit turns to high level when fifo of Rx channel is overflow."]
    #[inline(always)]
    pub fn infifo_ovf_l2_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The raw interrupt bit turns to high level when fifo of Rx channel is underflow."]
    #[inline(always)]
    pub fn infifo_udf_l2_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The raw interrupt bit turns to high level when fifo of Rx channel is overflow."]
    #[inline(always)]
    pub fn infifo_ovf_l3_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The raw interrupt bit turns to high level when fifo of Rx channel is underflow."]
    #[inline(always)]
    pub fn infifo_udf_l3_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The raw interrupt bit turns to high level when the last descriptor is done but fifo also remain data."]
    #[inline(always)]
    pub fn in_dscr_empty_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The raw interrupt bit turns to high level when reorder fifo is overflow."]
    #[inline(always)]
    pub fn infifo_ro_ovf_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - The raw interrupt bit turns to high level when reorder fifo is underflow."]
    #[inline(always)]
    pub fn infifo_ro_udf_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The raw interrupt bit turns to high level when dscr ready task fifo is overflow."]
    #[inline(always)]
    pub fn in_dscr_task_ovf_ch_int_raw(&mut self) -> crate::BitWriter<'_, IN_INT_RAW_CH_SPEC> {
        <crate::BitWriter<'_, IN_INT_RAW_CH_SPEC>>::new(self, 13)
    }
}
#[doc = "`IN_INT_RAW_CH%s` register"]
pub struct IN_INT_RAW_CH_SPEC;
unsafe impl crate::RegisterSpec for IN_INT_RAW_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
