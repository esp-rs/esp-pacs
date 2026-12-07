#[doc = "Register `DMARXCURRADDR_BUF` reader"]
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
}
#[doc = "`DMARXCURRADDR_BUF` register"]
pub struct DMARXCURRADDR_BUF_SPEC;
unsafe impl crate::RegisterSpec for DMARXCURRADDR_BUF_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
