#[doc = "Register `HOST_SLC_APBWIN_RDATA` reader"]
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
    pub fn host_slc_apbwin_rdata(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`HOST_SLC_APBWIN_RDATA` register"]
pub struct HOST_SLC_APBWIN_RDATA_SPEC;
unsafe impl crate::RegisterSpec for HOST_SLC_APBWIN_RDATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
