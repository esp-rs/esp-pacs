#[doc = "Register `IN_DSCR_BF1` reader"]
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
    #[doc = "Bits 0:31 - Represents the address of the previous receive descriptor x-1 that has already been fetched."]
    #[inline(always)]
    pub fn inlink_dscr_bf1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`IN_DSCR_BF1` register"]
pub struct IN_DSCR_BF1_SPEC;
unsafe impl crate::RegisterSpec for IN_DSCR_BF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
