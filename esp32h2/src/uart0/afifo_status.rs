#[doc = "Register `AFIFO_STATUS` reader"]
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
    #[doc = "Bit 0 - Full signal of APB TX AFIFO."]
    #[inline(always)]
    pub fn tx_afifo_full(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Empty signal of APB TX AFIFO."]
    #[inline(always)]
    pub fn tx_afifo_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Full signal of APB RX AFIFO."]
    #[inline(always)]
    pub fn rx_afifo_full(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Empty signal of APB RX AFIFO."]
    #[inline(always)]
    pub fn rx_afifo_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "`AFIFO_STATUS` register"]
pub struct AFIFO_STATUS_SPEC;
unsafe impl crate::RegisterSpec for AFIFO_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0a;
}
