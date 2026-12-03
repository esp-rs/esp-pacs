#[doc = "Register `IBUS2_ABANDON_CNT` reader"]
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
    #[doc = "Bits 0:15 - The bits are used to count the number of the abandoned ibus2 access."]
    #[inline(always)]
    pub fn ibus2_abandon_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`IBUS2_ABANDON_CNT` register"]
pub struct IBUS2_ABANDON_CNT_SPEC;
unsafe impl crate::RegisterSpec for IBUS2_ABANDON_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
