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
#[doc = "Configures the rxd pulse sampling submode. 4'd0: positive pulse start(data bit included) && positive pulse end(data bit included) 4'd1: positive pulse start(data bit included) && positive pulse end (data bit excluded) 4'd2: positive pulse start(data bit excluded) && positive pulse end (data bit included) 4'd3: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 4'd4: positive pulse start(data bit included) && length end 4'd5: positive pulse start(data bit excluded) && length end\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_PULSE_SUBMODE_SEL {
    #[doc = "0: Positive pulse start (included) and positive pulse end (included)."]
    StartIncEndInc = 0,
    #[doc = "1: Positive pulse start (included) and positive pulse end (excluded)."]
    StartIncEndExc = 1,
    #[doc = "2: Positive pulse start (excluded) and positive pulse end (included)."]
    StartExcEndInc = 2,
    #[doc = "3: Positive pulse start (excluded) and positive pulse end (excluded)."]
    StartExcEndExc = 3,
    #[doc = "4: Positive pulse start (included) and bit-length end."]
    StartIncLenEnd = 4,
    #[doc = "5: Positive pulse start (excluded) and bit-length end."]
    StartExcLenEnd = 5,
}
impl From<RX_PULSE_SUBMODE_SEL> for u8 {
    #[inline(always)]
    fn from(variant: RX_PULSE_SUBMODE_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RX_PULSE_SUBMODE_SEL {
    type Ux = u8;
}
impl crate::IsEnum for RX_PULSE_SUBMODE_SEL {}
impl crate::FieldReader<RX_PULSE_SUBMODE_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RX_PULSE_SUBMODE_SEL> {
        match self.bits {
            0 => Some(RX_PULSE_SUBMODE_SEL::StartIncEndInc),
            1 => Some(RX_PULSE_SUBMODE_SEL::StartIncEndExc),
            2 => Some(RX_PULSE_SUBMODE_SEL::StartExcEndInc),
            3 => Some(RX_PULSE_SUBMODE_SEL::StartExcEndExc),
            4 => Some(RX_PULSE_SUBMODE_SEL::StartIncLenEnd),
            5 => Some(RX_PULSE_SUBMODE_SEL::StartExcLenEnd),
            _ => None,
        }
    }
    #[doc = "Positive pulse start (included) and positive pulse end (included)."]
    #[inline(always)]
    pub fn is_start_inc_end_inc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::StartIncEndInc
    }
    #[doc = "Positive pulse start (included) and positive pulse end (excluded)."]
    #[inline(always)]
    pub fn is_start_inc_end_exc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::StartIncEndExc
    }
    #[doc = "Positive pulse start (excluded) and positive pulse end (included)."]
    #[inline(always)]
    pub fn is_start_exc_end_inc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::StartExcEndInc
    }
    #[doc = "Positive pulse start (excluded) and positive pulse end (excluded)."]
    #[inline(always)]
    pub fn is_start_exc_end_exc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::StartExcEndExc
    }
    #[doc = "Positive pulse start (included) and bit-length end."]
    #[inline(always)]
    pub fn is_start_inc_len_end(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::StartIncLenEnd
    }
    #[doc = "Positive pulse start (excluded) and bit-length end."]
    #[inline(always)]
    pub fn is_start_exc_len_end(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::StartExcLenEnd
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, RX_PULSE_SUBMODE_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Positive pulse start (included) and positive pulse end (included)."]
    #[inline(always)]
    pub fn start_inc_end_inc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::StartIncEndInc)
    }
    #[doc = "Positive pulse start (included) and positive pulse end (excluded)."]
    #[inline(always)]
    pub fn start_inc_end_exc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::StartIncEndExc)
    }
    #[doc = "Positive pulse start (excluded) and positive pulse end (included)."]
    #[inline(always)]
    pub fn start_exc_end_inc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::StartExcEndInc)
    }
    #[doc = "Positive pulse start (excluded) and positive pulse end (excluded)."]
    #[inline(always)]
    pub fn start_exc_end_exc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::StartExcEndExc)
    }
    #[doc = "Positive pulse start (included) and bit-length end."]
    #[inline(always)]
    pub fn start_inc_len_end(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::StartIncLenEnd)
    }
    #[doc = "Positive pulse start (excluded) and bit-length end."]
    #[inline(always)]
    pub fn start_exc_len_end(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::StartExcLenEnd)
    }
}
#[doc = "Configures the rxd sampling mode. 2'b00: external level enable mode 2'b01: external pulse enable mode 2'b10: internal software enable mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_SMP_MODE_SEL {
    #[doc = "0: External level enable mode."]
    ExternalLevel = 0,
    #[doc = "1: External pulse enable mode."]
    ExternalPulse = 1,
    #[doc = "2: Internal software enable mode."]
    Software      = 2,
}
impl From<RX_SMP_MODE_SEL> for u8 {
    #[inline(always)]
    fn from(variant: RX_SMP_MODE_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RX_SMP_MODE_SEL {
    type Ux = u8;
}
impl crate::IsEnum for RX_SMP_MODE_SEL {}
impl crate::FieldReader<RX_SMP_MODE_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RX_SMP_MODE_SEL> {
        match self.bits {
            0 => Some(RX_SMP_MODE_SEL::ExternalLevel),
            1 => Some(RX_SMP_MODE_SEL::ExternalPulse),
            2 => Some(RX_SMP_MODE_SEL::Software),
            _ => None,
        }
    }
    #[doc = "External level enable mode."]
    #[inline(always)]
    pub fn is_external_level(&self) -> bool {
        *self == RX_SMP_MODE_SEL::ExternalLevel
    }
    #[doc = "External pulse enable mode."]
    #[inline(always)]
    pub fn is_external_pulse(&self) -> bool {
        *self == RX_SMP_MODE_SEL::ExternalPulse
    }
    #[doc = "Internal software enable mode."]
    #[inline(always)]
    pub fn is_software(&self) -> bool {
        *self == RX_SMP_MODE_SEL::Software
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, RX_SMP_MODE_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "External level enable mode."]
    #[inline(always)]
    pub fn external_level(self) -> &'a mut REG::W {
        self.variant(RX_SMP_MODE_SEL::ExternalLevel)
    }
    #[doc = "External pulse enable mode."]
    #[inline(always)]
    pub fn external_pulse(self) -> &'a mut REG::W {
        self.variant(RX_SMP_MODE_SEL::ExternalPulse)
    }
    #[doc = "Internal software enable mode."]
    #[inline(always)]
    pub fn software(self) -> &'a mut REG::W {
        self.variant(RX_SMP_MODE_SEL::Software)
    }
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
    pub fn rx_pulse_submode_sel(&self) -> crate::FieldReader<RX_PULSE_SUBMODE_SEL> {
        <crate::FieldReader<RX_PULSE_SUBMODE_SEL>>::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bits 30:31 - Configures the rxd sampling mode. 2'b00: external level enable mode 2'b01: external pulse enable mode 2'b10: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(&self) -> crate::FieldReader<RX_SMP_MODE_SEL> {
        <crate::FieldReader<RX_SMP_MODE_SEL>>::new(((self.bits >> 30) & 3) as u8)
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
    pub fn rx_pulse_submode_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 3, RX_PULSE_SUBMODE_SEL> {
        <crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 3, RX_PULSE_SUBMODE_SEL>>::new(self, 27)
    }
    #[doc = "Bits 30:31 - Configures the rxd sampling mode. 2'b00: external level enable mode 2'b01: external pulse enable mode 2'b10: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 2, RX_SMP_MODE_SEL> {
        <crate::FieldWriter<'_, RX_MODE_CFG_SPEC, 2, RX_SMP_MODE_SEL>>::new(self, 30)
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
