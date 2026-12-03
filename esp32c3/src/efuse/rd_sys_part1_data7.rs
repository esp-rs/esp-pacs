#[doc = "Register `RD_SYS_PART1_DATA7` reader"]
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
    #[doc = "Bits 0:31 - Stores the seventh 32 bits of the first part of system data."]
    #[inline(always)]
    pub fn sys_data_part1_7(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_SYS_PART1_DATA7` register"]
pub struct RD_SYS_PART1_DATA7_SPEC;
unsafe impl crate::RegisterSpec for RD_SYS_PART1_DATA7_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
