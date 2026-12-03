#[doc = "Register `HOST_SLCHOST_PKT_LEN0` reader"]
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
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn host_hostslc0_len0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
#[doc = "`HOST_SLCHOST_PKT_LEN0` register"]
pub struct HOST_SLCHOST_PKT_LEN0_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLCHOST_PKT_LEN0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
