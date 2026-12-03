#[doc = "Register `LP_PERI1_1` reader"]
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
    #[doc = "Bits 0:23 - Represents the access address (bit27~bit0) when lp_peri1 pms has been triggered.\\\\"]
    #[inline(always)]
    pub fn lp_peri1_pms_exception_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:31 - Represents the access address (bit31~bit28) when lp_peri1 pms has been triggered.\\\\"]
    #[inline(always)]
    pub fn lp_peri1_pms_exception_addr_const(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`LP_PERI1_1` register"]
pub struct LP_PERI1_1_SPEC;
unsafe impl crate::RegisterSpec for LP_PERI1_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x2000_0000;
}
