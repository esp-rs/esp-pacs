#[doc = "Register `DTXFSTS` reader"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ineptxfspcavail(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`DTXFSTS` register"]
pub struct DTXFSTS_SPEC;
unsafe impl crate::RegisterSpec for DTXFSTS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
