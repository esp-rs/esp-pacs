#[doc = "Register `IN_DSCR` reader"]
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
    #[doc = "Bits 0:31 - Represents the address of the next receive descriptor x+1 pointed by the current receive descriptor that has already been fetched."]
    #[inline(always)]
    pub fn inlink_dscr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`IN_DSCR` register"]
pub struct IN_DSCR_SPEC;
unsafe impl crate::RegisterSpec for IN_DSCR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
