#[doc = "Register `DBUS2_ACS_CNT` reader"]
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
    #[doc = "Bits 0:31 - The bits are used to count the number of dbus2 access dcache."]
    #[inline(always)]
    pub fn dbus2_acs_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DBUS2_ACS_CNT` register"]
pub struct DBUS2_ACS_CNT_SPEC;
unsafe impl crate::RegisterSpec for DBUS2_ACS_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
