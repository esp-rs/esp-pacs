#[doc = "Register `RD_REPEAT_DATA_ERR4` reader"]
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
    #[doc = "Bits 0:21 - Represents the programming error of EFUSE_HYS_EN_PAD1"]
    #[inline(always)]
    pub fn hys_en_pad1_err(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bit 22 - Represents the programming error of EFUSE_FLASH_LDO_POWER_SEL"]
    #[inline(always)]
    pub fn flash_ldo_power_sel_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
#[doc = "`RD_REPEAT_DATA_ERR4` register"]
pub struct RD_REPEAT_DATA_ERR4_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA_ERR4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
