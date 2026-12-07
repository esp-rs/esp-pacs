#[doc = "Register `IN_EP3_ST` reader"]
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
    #[doc = "Bits 0:1 - State of IN Endpoint 3."]
    #[inline(always)]
    pub fn in_ep3_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:8 - Write data address of IN endpoint 3."]
    #[inline(always)]
    pub fn in_ep3_wr_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x7f) as u8)
    }
    #[doc = "Bits 9:15 - Read data address of IN endpoint 3."]
    #[inline(always)]
    pub fn in_ep3_rd_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x7f) as u8)
    }
}
#[doc = "`IN_EP3_ST` register"]
pub struct IN_EP3_ST_SPEC;
unsafe impl crate::RegisterSpec for IN_EP3_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x01;
}
