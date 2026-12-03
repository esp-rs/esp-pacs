#[doc = "Register `H_MEM[%s]` reader"]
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
    #[doc = "Bits 0:31 - GCM hash subkey"]
    #[inline(always)]
    pub fn h(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`H_MEM[%s]` register"]
pub struct H_MEM_SPEC;
unsafe impl crate::RegisterSpec for H_MEM_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
