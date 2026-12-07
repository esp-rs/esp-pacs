#[doc = "Register `GRXSTSP` reader"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn chnum(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:14"]
    #[inline(always)]
    pub fn bcnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x07ff) as u16)
    }
    #[doc = "Bits 15:16"]
    #[inline(always)]
    pub fn dpid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 3) as u8)
    }
    #[doc = "Bits 17:20"]
    #[inline(always)]
    pub fn pktsts(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bits 21:24"]
    #[inline(always)]
    pub fn fn_(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x0f) as u8)
    }
}
#[doc = "`GRXSTSP` register"]
pub struct GRXSTSP_SPEC;
unsafe impl crate::RegisterSpec for GRXSTSP_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
