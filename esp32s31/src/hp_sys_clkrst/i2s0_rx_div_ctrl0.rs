#[doc = "Register `I2S0_RX_DIV_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2S0_RX_DIV_CTRL0` writer"]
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
    #[doc = "Bits 0:8 - need_des"]
    #[inline(always)]
    pub fn rx_div_x(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:17 - need_des"]
    #[inline(always)]
    pub fn rx_div_y(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x01ff) as u16)
    }
    #[doc = "Bits 18:26 - need_des"]
    #[inline(always)]
    pub fn rx_div_z(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x01ff) as u16)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn rx_div_yn1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - need_des"]
    #[inline(always)]
    pub fn rx_div_x(&mut self) -> crate::FieldWriter<'_, I2S0_RX_DIV_CTRL0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, I2S0_RX_DIV_CTRL0_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:17 - need_des"]
    #[inline(always)]
    pub fn rx_div_y(&mut self) -> crate::FieldWriter<'_, I2S0_RX_DIV_CTRL0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, I2S0_RX_DIV_CTRL0_SPEC, 9, u16>>::new(self, 9)
    }
    #[doc = "Bits 18:26 - need_des"]
    #[inline(always)]
    pub fn rx_div_z(&mut self) -> crate::FieldWriter<'_, I2S0_RX_DIV_CTRL0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, I2S0_RX_DIV_CTRL0_SPEC, 9, u16>>::new(self, 18)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn rx_div_yn1(&mut self) -> crate::BitWriter<'_, I2S0_RX_DIV_CTRL0_SPEC> {
        <crate::BitWriter<'_, I2S0_RX_DIV_CTRL0_SPEC>>::new(self, 27)
    }
}
#[doc = "`I2S0_RX_DIV_CTRL0` register"]
pub struct I2S0_RX_DIV_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for I2S0_RX_DIV_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
