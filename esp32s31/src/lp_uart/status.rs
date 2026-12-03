#[doc = "Register `STATUS` reader"]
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
    #[doc = "Bits 3:7 - Represents the number of valid data bytes in RX FIFO."]
    #[inline(always)]
    pub fn rxfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bit 13 - Represents the level of the internal LP UART DSR signal."]
    #[inline(always)]
    pub fn dsrn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Represents the level of the internal LP UART CTS signal."]
    #[inline(always)]
    pub fn ctsn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Represents the level of the internal LP UART RXD signal."]
    #[inline(always)]
    pub fn rxd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 19:23 - Represents the number of valid data bytes in RX FIFO."]
    #[inline(always)]
    pub fn txfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x1f) as u8)
    }
    #[doc = "Bit 29 - Represents the level of the internal LP UART DTR signal."]
    #[inline(always)]
    pub fn dtrn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Represents the level of the internal LP UART RTS signal."]
    #[inline(always)]
    pub fn rtsn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Represents the level of the internal LP UART TXD signal."]
    #[inline(always)]
    pub fn txd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`STATUS` register"]
pub struct STATUS_SPEC;
unsafe impl crate::RegisterSpec for STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0xe000_c000;
}
