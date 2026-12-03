#[doc = "Register `RD_MAC_SYS5` reader"]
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
    #[doc = "Bits 0:3 - Use to configure charge pump voltage gain.\\\\"]
    #[inline(always)]
    pub fn pump_drv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:31 - Represents the second 28-bit of zeroth part of system data."]
    #[inline(always)]
    pub fn sys_data_part0_2(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 4) & 0x0fff_ffff)
    }
}
#[doc = "`RD_MAC_SYS5` register"]
pub struct RD_MAC_SYS5_SPEC;
unsafe impl crate::RegisterSpec for RD_MAC_SYS5_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
