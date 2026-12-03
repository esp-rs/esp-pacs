#[doc = "Register `DMARXPOLLDEMAND` reader"]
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
#[doc = "`DMARXPOLLDEMAND` register"]
pub struct DMARXPOLLDEMAND_SPEC;
unsafe impl crate::RegisterSpec for DMARXPOLLDEMAND_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
