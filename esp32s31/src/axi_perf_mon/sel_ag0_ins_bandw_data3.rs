#[doc = "Register `SEL_AG0_INS_BANDW_DATA3` reader"]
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
    #[doc = "Bits 0:31 - The latest x bandwidth date num in config time record for sel agent, \\[15:0\\] for Read and \\[31:16\\] for write"]
    #[inline(always)]
    pub fn sel_ag0_ins_bandw_data3(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`SEL_AG0_INS_BANDW_DATA3` register"]
pub struct SEL_AG0_INS_BANDW_DATA3_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG0_INS_BANDW_DATA3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
