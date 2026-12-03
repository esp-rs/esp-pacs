#[doc = "Register `DEV_CHAR_TABLE10_LOC3` reader"]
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
    #[doc = "Bits 0:31 - NA"]
    #[inline(always)]
    pub fn dct_dev10_loc3(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DEV_CHAR_TABLE10_LOC3` register"]
pub struct DEV_CHAR_TABLE10_LOC3_SPEC;
unsafe impl crate::RegisterSpec for DEV_CHAR_TABLE10_LOC3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
