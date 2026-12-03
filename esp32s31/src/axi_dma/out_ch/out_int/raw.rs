#[doc = "Register `RAW` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RAW` writer"]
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
    #[doc = "Bit 0 - The raw interrupt bit turns to high level when the last data pointed by one outlink descriptor has been transmitted to peripherals for Tx channel0."]
    #[inline(always)]
    pub fn out_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The raw interrupt bit turns to high level when the last data pointed by one outlink descriptor has been read from memory for Tx channel0."]
    #[inline(always)]
    pub fn out_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The raw interrupt bit turns to high level when detecting outlink descriptor error including owner error and the second and third word error of outlink descriptor for Tx channel0."]
    #[inline(always)]
    pub fn out_dscr_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The raw interrupt bit turns to high level when data corresponding a outlink (includes one link descriptor or few link descriptors) is transmitted out for Tx channel0."]
    #[inline(always)]
    pub fn out_total_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is overflow."]
    #[inline(always)]
    pub fn outfifo_l1_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is underflow."]
    #[inline(always)]
    pub fn outfifo_l1_udf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is overflow."]
    #[inline(always)]
    pub fn outfifo_l2_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is underflow."]
    #[inline(always)]
    pub fn outfifo_l2_udf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is overflow."]
    #[inline(always)]
    pub fn outfifo_l3_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is underflow."]
    #[inline(always)]
    pub fn outfifo_l3_udf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The raw interrupt bit turns to high level when the dma switch to new link for Tx channel0."]
    #[inline(always)]
    pub fn out_link_switch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The raw interrupt bit turns to high level when the last data pointed by one outlink descriptor has been transmitted to peripherals for Tx channel0."]
    #[inline(always)]
    pub fn out_done(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The raw interrupt bit turns to high level when the last data pointed by one outlink descriptor has been read from memory for Tx channel0."]
    #[inline(always)]
    pub fn out_eof(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The raw interrupt bit turns to high level when detecting outlink descriptor error including owner error and the second and third word error of outlink descriptor for Tx channel0."]
    #[inline(always)]
    pub fn out_dscr_err(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The raw interrupt bit turns to high level when data corresponding a outlink (includes one link descriptor or few link descriptors) is transmitted out for Tx channel0."]
    #[inline(always)]
    pub fn out_total_eof(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is overflow."]
    #[inline(always)]
    pub fn outfifo_l1_ovf(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is underflow."]
    #[inline(always)]
    pub fn outfifo_l1_udf(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is overflow."]
    #[inline(always)]
    pub fn outfifo_l2_ovf(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is underflow."]
    #[inline(always)]
    pub fn outfifo_l2_udf(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is overflow."]
    #[inline(always)]
    pub fn outfifo_l3_ovf(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - This raw interrupt bit turns to high level when level 1 fifo of Tx channel0 is underflow."]
    #[inline(always)]
    pub fn outfifo_l3_udf(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The raw interrupt bit turns to high level when the dma switch to new link for Tx channel0."]
    #[inline(always)]
    pub fn out_link_switch(&mut self) -> crate::BitWriter<'_, RAW_SPEC> {
        <crate::BitWriter<'_, RAW_SPEC>>::new(self, 10)
    }
}
#[doc = "`RAW` register"]
pub struct RAW_SPEC;
unsafe impl crate::RegisterSpec for RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
