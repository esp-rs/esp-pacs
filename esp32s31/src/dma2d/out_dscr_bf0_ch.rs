#[doc = "Register `OUT_DSCR_BF0_CH%s` reader"]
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
    #[doc = "Bits 0:31 - The address of the last outlink descriptor's next address y-1."]
    #[inline(always)]
    pub fn outlink_dscr_bf0_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`OUT_DSCR_BF0_CH%s` register"]
pub struct OUT_DSCR_BF0_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_DSCR_BF0_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
