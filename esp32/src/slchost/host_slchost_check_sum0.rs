#[doc = "Register `HOST_SLCHOST_CHECK_SUM0` reader"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn host_slchost_check_sum0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`HOST_SLCHOST_CHECK_SUM0` register"]
pub struct HOST_SLCHOST_CHECK_SUM0_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_CHECK_SUM0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
