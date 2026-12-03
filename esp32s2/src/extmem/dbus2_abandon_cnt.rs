#[doc = "Register `DBUS2_ABANDON_CNT` reader"]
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
    #[doc = "Bits 0:15 - The bits are used to count the number of the abandoned dbus2 access."]
    #[inline(always)]
    pub fn dbus2_abandon_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "`DBUS2_ABANDON_CNT` register"]
pub struct DBUS2_ABANDON_CNT_SPEC;
unsafe impl crate::RegisterSpec for DBUS2_ABANDON_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
