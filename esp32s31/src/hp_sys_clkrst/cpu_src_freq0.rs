#[doc = "Register `CPU_SRC_FREQ0` reader"]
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
    #[doc = "Bits 0:31 - cpu source clock frequency, step by 0.25MHz"]
    #[inline(always)]
    pub fn cpu_src_freq(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CPU_SRC_FREQ0` register"]
pub struct CPU_SRC_FREQ0_SPEC;
unsafe impl crate::RegisterSpec for CPU_SRC_FREQ0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
