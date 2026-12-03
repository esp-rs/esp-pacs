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
    #[doc = "Bits 0:23 - This register stores the current uart rx mem read address and rx mem write address"]
    #[inline(always)]
    pub fn mem_rx_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 2:12 - This register stores the rx mem read address"]
    #[inline(always)]
    pub fn mem_rx_rd_addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x07ff) as u16)
    }
    #[doc = "Bits 13:23 - This register stores the rx mem write address"]
    #[inline(always)]
    pub fn mem_rx_wr_addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 13) & 0x07ff) as u16)
    }
}
#[doc = "`MEM_RX_STATUS` register"]
pub struct MEM_RX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for MEM_RX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
