#[doc = "Register `MEM_RX_STATUS` reader"]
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
    #[doc = "Bits 0:7 - This register stores the offset read address in RX-SRAM."]
    #[inline(always)]
    pub fn rx_sram_raddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 9:16 - This register stores the offset write address in Rx-SRAM."]
    #[inline(always)]
    pub fn rx_sram_waddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
}
#[doc = "`MEM_RX_STATUS` register"]
pub struct MEM_RX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for MEM_RX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0001_0080;
}
