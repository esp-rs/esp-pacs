#[doc = "Register `OUTLINK_DSCR_BF0` reader"]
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
    #[doc = "Bits 0:31 - The address of the last transmit descriptor y-1."]
    #[inline(always)]
    pub fn outlink_dscr_bf0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`OUTLINK_DSCR_BF0` register"]
pub struct OUTLINK_DSCR_BF0_SPEC;
unsafe impl crate::RegisterSpec for OUTLINK_DSCR_BF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
