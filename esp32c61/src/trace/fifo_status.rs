#[doc = "Register `FIFO_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represent whether the FIFO is empty. \\\\1: Empty \\\\0: Not empty"]
    #[inline(always)]
    pub fn fifo_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Represent the state of the encoder: \\\\0: Idle state \\\\1: Working state\\\\ 2: Wait state becasue hart is halted or in reset \\\\3: Lost state\\\\"]
    #[inline(always)]
    pub fn work_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
}
#[doc = "`FIFO_STATUS` register"]
pub struct FIFO_STATUS_SPEC;
unsafe impl crate::RegisterSpec for FIFO_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x01;
}
