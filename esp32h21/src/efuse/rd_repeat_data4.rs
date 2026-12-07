#[doc = "Register `RD_REPEAT_DATA4` reader"]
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
    #[doc = "Bits 0:21 - Represents whether to enable the hysteresis function of pad 6-27.\\\\ 0: Disabled\\\\ 1: Enabled\\\\"]
    #[inline(always)]
    pub fn hys_en_pad1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bit 22 - Represents which flash LDO is selected.\\\\ 0: FLASH LDO 1P8.\\\\ 1: FLASH LDO 1P2.\\\\"]
    #[inline(always)]
    pub fn flash_ldo_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
#[doc = "`RD_REPEAT_DATA4` register"]
pub struct RD_REPEAT_DATA4_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
