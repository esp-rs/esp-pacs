#[doc = "Register `IN_DSCR_BF1_CH%s` reader"]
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
    #[doc = "Bits 0:31 - The address of the second-to-last inlink descriptor's next address x-2."]
    #[inline(always)]
    pub fn inlink_dscr_bf1_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`IN_DSCR_BF1_CH%s` register"]
pub struct IN_DSCR_BF1_CH_SPEC;
unsafe impl crate::RegisterSpec for IN_DSCR_BF1_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
