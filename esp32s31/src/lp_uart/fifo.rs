#[doc = "Register `FIFO` reader"]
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
    #[doc = "Bits 0:7 - Represents the data LP UART 0 read from FIFO.\\\\ Measurement unit: byte."]
    #[inline(always)]
    pub fn rxfifo_rd_byte(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`FIFO` register"]
pub struct FIFO_SPEC;
unsafe impl crate::RegisterSpec for FIFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
