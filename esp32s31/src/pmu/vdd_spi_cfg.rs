#[doc = "Register `VDD_SPI_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VDD_SPI_CFG` writer"]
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
    pub fn flash_sw_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn flash_power_sel_sw_ctrl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:11 - need_des"]
    #[inline(always)]
    pub fn flash_switch_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x03ff) as u16)
    }
    #[doc = "Bits 12:21 - need_des"]
    #[inline(always)]
    pub fn flash_stable_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn flash_cooldown_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn flash_sw_power_sel(&mut self) -> crate::BitWriter<'_, VDD_SPI_CFG_SPEC> {
        <crate::BitWriter<'_, VDD_SPI_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn flash_power_sel_sw_ctrl(&mut self) -> crate::BitWriter<'_, VDD_SPI_CFG_SPEC> {
        <crate::BitWriter<'_, VDD_SPI_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:11 - need_des"]
    #[inline(always)]
    pub fn flash_switch_time(&mut self) -> crate::FieldWriter<'_, VDD_SPI_CFG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, VDD_SPI_CFG_SPEC, 10, u16>>::new(self, 2)
    }
    #[doc = "Bits 12:21 - need_des"]
    #[inline(always)]
    pub fn flash_stable_time(&mut self) -> crate::FieldWriter<'_, VDD_SPI_CFG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, VDD_SPI_CFG_SPEC, 10, u16>>::new(self, 12)
    }
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn flash_cooldown_time(&mut self) -> crate::FieldWriter<'_, VDD_SPI_CFG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, VDD_SPI_CFG_SPEC, 10, u16>>::new(self, 22)
    }
}
#[doc = "`VDD_SPI_CFG` register"]
pub struct VDD_SPI_CFG_SPEC;
unsafe impl crate::RegisterSpec for VDD_SPI_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0288_04b0;
}
