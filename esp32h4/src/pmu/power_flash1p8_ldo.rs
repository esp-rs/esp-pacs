#[doc = "Register `POWER_FLASH1P8_LDO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_FLASH1P8_LDO` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn flash1p8_ldo_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_thru(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_standby(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_power_adjust(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_endet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn flash1p8_bypass_ldo_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn flash1p8_xpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn flash1p8_thru(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn flash1p8_standby(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:29 - need_des"]
    #[inline(always)]
    pub fn flash1p8_power_adjust(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x0f) as u8)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn flash1p8_endet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_xpd(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_thru(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_standby(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_power_adjust(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn flash1p8_sw_en_endet(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn flash1p8_bypass_ldo_rdy(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn flash1p8_xpd(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn flash1p8_thru(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn flash1p8_standby(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:29 - need_des"]
    #[inline(always)]
    pub fn flash1p8_power_adjust(&mut self) -> crate::FieldWriter<'_, POWER_FLASH1P8_LDO_SPEC, 4> {
        <crate::FieldWriter<'_, POWER_FLASH1P8_LDO_SPEC, 4>>::new(self, 26)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn flash1p8_endet(&mut self) -> crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC> {
        <crate::BitWriter<'_, POWER_FLASH1P8_LDO_SPEC>>::new(self, 31)
    }
}
#[doc = "`POWER_FLASH1P8_LDO` register"]
pub struct POWER_FLASH1P8_LDO_SPEC;
unsafe impl crate::RegisterSpec for POWER_FLASH1P8_LDO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100_0001;
}
