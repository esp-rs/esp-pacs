#[doc = "Register `RX_MODE_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_MODE_CFG` writer"]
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
    #[doc = "Bits 21:24 - Configures rx external enable signal selection from IO PAD."]
    #[inline(always)]
    pub fn rx_ext_en_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x0f) as u8)
    }
    #[doc = "Bit 25 - Set this bit to enable data sampling by software."]
    #[inline(always)]
    pub fn rx_sw_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set this bit to invert the external enable signal."]
    #[inline(always)]
    pub fn rx_ext_en_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:29 - Configures the rxd pulse sampling submode. 4'd0: positive pulse start(data bit included) && positive pulse end(data bit included) 4'd1: positive pulse start(data bit included) && positive pulse end (data bit excluded) 4'd2: positive pulse start(data bit excluded) && positive pulse end (data bit included) 4'd3: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 4'd4: positive pulse start(data bit included) && length end 4'd5: positive pulse start(data bit excluded) && length end"]
    #[inline(always)]
    pub fn rx_pulse_submode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bits 30:31 - Configures the rxd sampling mode. 2'b00: external level enable mode 2'b01: external pulse enable mode 2'b10: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 21:24 - Configures rx external enable signal selection from IO PAD."]
    #[inline(always)]
    pub fn rx_ext_en_sel(&mut self) -> crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 4>>::new(self, 21)
    }
    #[doc = "Bit 25 - Set this bit to enable data sampling by software."]
    #[inline(always)]
    pub fn rx_sw_en(&mut self) -> crate::BitWriter<'_, RX_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, RX_MODE_CFG_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set this bit to invert the external enable signal."]
    #[inline(always)]
    pub fn rx_ext_en_inv(&mut self) -> crate::BitWriter<'_, RX_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, RX_MODE_CFG_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:29 - Configures the rxd pulse sampling submode. 4'd0: positive pulse start(data bit included) && positive pulse end(data bit included) 4'd1: positive pulse start(data bit included) && positive pulse end (data bit excluded) 4'd2: positive pulse start(data bit excluded) && positive pulse end (data bit included) 4'd3: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 4'd4: positive pulse start(data bit included) && length end 4'd5: positive pulse start(data bit excluded) && length end"]
    #[inline(always)]
    pub fn rx_pulse_submode_sel(&mut self) -> crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 3>>::new(self, 27)
    }
    #[doc = "Bits 30:31 - Configures the rxd sampling mode. 2'b00: external level enable mode 2'b01: external pulse enable mode 2'b10: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(&mut self) -> crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`RX_MODE_CFG` register"]
pub struct RX_MODE_CFG_SPEC;
unsafe impl crate::RegisterSpec for RX_MODE_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00e0_0000;
}
