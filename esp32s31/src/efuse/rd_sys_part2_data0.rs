#[doc = "Register `RD_SYS_PART2_DATA0` reader"]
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
    #[doc = "Bits 0:31 - Represents the zeroth 32-bit of second part of system data."]
    #[inline(always)]
    pub fn sys_data_part2_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RD_SYS_PART2_DATA0` register"]
pub struct RD_SYS_PART2_DATA0_SPEC;
unsafe impl crate::RegisterSpec for RD_SYS_PART2_DATA0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
