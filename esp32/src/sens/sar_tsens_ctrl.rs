#[doc = "Register `SAR_TSENS_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TSENS_CTRL` writer"]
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
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn tsens_xpd_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tsens_xpd_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tsens_clk_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tsens_clk_gated(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - invert temperature sensor data"]
    #[inline(always)]
    pub fn tsens_in_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23 - temperature sensor clock divider"]
    #[inline(always)]
    pub fn tsens_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - temperature sensor power up"]
    #[inline(always)]
    pub fn tsens_power_up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: dump out & power up controlled by SW 0: by FSM"]
    #[inline(always)]
    pub fn tsens_power_up_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - temperature sensor dump out only active when reg_tsens_power_up_force = 1"]
    #[inline(always)]
    pub fn tsens_dump_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn tsens_xpd_wait(&mut self) -> crate::FieldWriter<'_, SAR_TSENS_CTRL_SPEC, 12, u16> {
        <crate::FieldWriter<'_, SAR_TSENS_CTRL_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn tsens_xpd_force(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn tsens_clk_inv(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn tsens_clk_gated(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - invert temperature sensor data"]
    #[inline(always)]
    pub fn tsens_in_inv(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:23 - temperature sensor clock divider"]
    #[inline(always)]
    pub fn tsens_clk_div(&mut self) -> crate::FieldWriter<'_, SAR_TSENS_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_TSENS_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - temperature sensor power up"]
    #[inline(always)]
    pub fn tsens_power_up(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: dump out & power up controlled by SW 0: by FSM"]
    #[inline(always)]
    pub fn tsens_power_up_force(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - temperature sensor dump out only active when reg_tsens_power_up_force = 1"]
    #[inline(always)]
    pub fn tsens_dump_out(&mut self) -> crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC> {
        <crate::BitWriter<'_, SAR_TSENS_CTRL_SPEC>>::new(self, 26)
    }
}
#[doc = "`SAR_TSENS_CTRL` register"]
pub struct SAR_TSENS_CTRL_SPEC;
unsafe impl crate::RegisterSpec for SAR_TSENS_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0006_6002;
}
