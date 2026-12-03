#[doc = "Register `RD_MAC_SYS3` reader"]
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
    #[doc = "Bits 0:17 - Reserved."]
    #[inline(always)]
    pub fn mac_reserved_2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:31 - Represents the first 14-bit of zeroth part of system data."]
    #[inline(always)]
    pub fn sys_data_part0_0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x3fff) as u16)
    }
}
#[doc = "`RD_MAC_SYS3` register"]
pub struct RD_MAC_SYS3_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
