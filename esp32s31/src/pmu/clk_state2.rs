#[doc = "Register `CLK_STATE2` reader"]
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
    #[doc = "Bits 0:31 - need_des"]
    #[inline(always)]
    pub fn pmu_icg_apb_en_state(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CLK_STATE2` register"]
pub struct CLK_STATE2_SPEC;
unsafe impl crate::RegisterSpec for CLK_STATE2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0xffff_ffff;
}
