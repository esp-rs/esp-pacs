#[doc = "Register `VID_VSA_LINES_ACT` reader"]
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
    #[doc = "Bits 0:9 - NA"]
    #[inline(always)]
    pub fn vsa_lines_act(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "`VID_VSA_LINES_ACT` register"]
pub struct VID_VSA_LINES_ACT_SPEC;
unsafe impl crate::RegisterSpec for VID_VSA_LINES_ACT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
