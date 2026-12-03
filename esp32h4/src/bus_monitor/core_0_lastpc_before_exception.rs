#[doc = "Register `CORE_0_LASTPC_BEFORE_EXCEPTION` reader"]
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
    #[doc = "Bits 0:31 - Represents the PC of the last command before the HP CPU enters exception."]
    #[inline(always)]
    pub fn core_0_lastpc_before_exc(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_0_LASTPC_BEFORE_EXCEPTION` register"]
pub struct CORE_0_LASTPC_BEFORE_EXCEPTION_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_LASTPC_BEFORE_EXCEPTION_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
