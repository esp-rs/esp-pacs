#[doc = "Register `SEL_AG2_INS_BANDW_DATA2` reader"]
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
    pub fn sel_ag2_ins_bandw_data2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`SEL_AG2_INS_BANDW_DATA2` register"]
pub struct SEL_AG2_INS_BANDW_DATA2_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG2_INS_BANDW_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
