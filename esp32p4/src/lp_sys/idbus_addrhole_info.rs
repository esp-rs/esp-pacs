#[doc = "Register `IDBUS_ADDRHOLE_INFO` reader"]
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
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn idbus_addrhole_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn idbus_addrhole_wr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn idbus_addrhole_secure(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "`IDBUS_ADDRHOLE_INFO` register"]
pub struct IDBUS_ADDRHOLE_INFO_SPEC;
unsafe impl crate::RegisterSpec for IDBUS_ADDRHOLE_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
