#[doc = "Register `TIMEOUT_INFO` reader"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn reg_timeout_slave(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:9"]
    #[inline(always)]
    pub fn reg_timeout_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x7f) as u8)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn reg_timeout_wr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
#[doc = "`TIMEOUT_INFO` register"]
pub struct TIMEOUT_INFO_SPEC;
unsafe impl crate::RegisterSpec for TIMEOUT_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
