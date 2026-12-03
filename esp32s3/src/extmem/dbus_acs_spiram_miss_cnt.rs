#[doc = "Register `DBUS_ACS_SPIRAM_MISS_CNT` reader"]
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
    #[doc = "Bits 0:31 - The bits are used to count the number of the cache miss caused by dbus access spiram."]
    #[inline(always)]
    pub fn dbus_acs_spiram_miss_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DBUS_ACS_SPIRAM_MISS_CNT` register"]
pub struct DBUS_ACS_SPIRAM_MISS_CNT_SPEC;
unsafe impl crate::RegisterSpec for DBUS_ACS_SPIRAM_MISS_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
