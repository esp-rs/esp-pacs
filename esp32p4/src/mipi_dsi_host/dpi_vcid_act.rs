#[doc = "Register `DPI_VCID_ACT` reader"]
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
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn dpi_vcid_act(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
#[doc = "`DPI_VCID_ACT` register"]
pub struct DPI_VCID_ACT_SPEC;
unsafe impl crate::RegisterSpec for DPI_VCID_ACT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
