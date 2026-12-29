#[doc = "Register `RX_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CFG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Write 0 to select eof generated manchnism by configured data byte length. Write 1 to select eof generated manchnism by external enable signal.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_EOF_GEN_SEL {
    #[doc = "0: Generate EOF by configured data byte length."]
    DataLen        = 0,
    #[doc = "1: Generate EOF by external enable signal."]
    ExternalEnable = 1,
}
impl From<RX_EOF_GEN_SEL> for bool {
    #[inline(always)]
    fn from(variant: RX_EOF_GEN_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_EOF_GEN_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_EOF_GEN_SEL {
        match self.bits {
            false => RX_EOF_GEN_SEL::DataLen,
            true => RX_EOF_GEN_SEL::ExternalEnable,
        }
    }
    #[doc = "Generate EOF by configured data byte length."]
    #[inline(always)]
    pub fn is_data_len(&self) -> bool {
        *self == RX_EOF_GEN_SEL::DataLen
    }
    #[doc = "Generate EOF by external enable signal."]
    #[inline(always)]
    pub fn is_external_enable(&self) -> bool {
        *self == RX_EOF_GEN_SEL::ExternalEnable
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_EOF_GEN_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate EOF by configured data byte length."]
    #[inline(always)]
    pub fn data_len(self) -> &'a mut REG::W {
        self.variant(RX_EOF_GEN_SEL::DataLen)
    }
    #[doc = "Generate EOF by external enable signal."]
    #[inline(always)]
    pub fn external_enable(self) -> &'a mut REG::W {
        self.variant(RX_EOF_GEN_SEL::ExternalEnable)
    }
}
#[doc = "Pulse submode selection. 0000: positive pulse start(data bit included) && positive pulse end(data bit included) 0001: positive pulse start(data bit included) && positive pulse end (data bit excluded) 0010: positive pulse start(data bit excluded) && positive pulse end (data bit included) 0011: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 0100: positive pulse start(data bit included) && length end 0101: positive pulse start(data bit excluded) && length end 0110: negative pulse start(data bit included) && negative pulse end(data bit included) 0111: negative pulse start(data bit included) && negative pulse end (data bit excluded) 1000: negative pulse start(data bit excluded) && negative pulse end (data bit included) 1001: negative pulse start(data bit excluded) && negative pulse end (data bit excluded) 1010: negative pulse start(data bit included) && length end 1011: negative pulse start(data bit excluded) && length end\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_PULSE_SUBMODE_SEL {
    #[doc = "0: Positive pulse start (data included) and positive pulse end (data included)."]
    PosStartIncEndInc = 0,
    #[doc = "1: Positive pulse start (data included) and positive pulse end (data excluded)."]
    PosStartIncEndExc = 1,
    #[doc = "2: Positive pulse start (data excluded) and positive pulse end (data included)."]
    PosStartExcEndInc = 2,
    #[doc = "3: Positive pulse start (data excluded) and positive pulse end (data excluded)."]
    PosStartExcEndExc = 3,
    #[doc = "4: Positive pulse start (data included) and length end."]
    PosStartIncLenEnd = 4,
    #[doc = "5: Positive pulse start (data excluded) and length end."]
    PosStartExcLenEnd = 5,
    #[doc = "6: Negative pulse start (data included) and negative pulse end (data included)."]
    NegStartIncEndInc = 6,
    #[doc = "7: Negative pulse start (data included) and negative pulse end (data excluded)."]
    NegStartIncEndExc = 7,
    #[doc = "8: Negative pulse start (data excluded) and negative pulse end (data included)."]
    NegStartExcEndInc = 8,
    #[doc = "9: Negative pulse start (data excluded) and negative pulse end (data excluded)."]
    NegStartExcEndExc = 9,
    #[doc = "10: Negative pulse start (data included) and length end."]
    NegStartIncLenEnd = 10,
    #[doc = "11: Negative pulse start (data excluded) and length end."]
    NegStartExcLenEnd = 11,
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
            0 => Some(RX_PULSE_SUBMODE_SEL::PosStartIncEndInc),
            1 => Some(RX_PULSE_SUBMODE_SEL::PosStartIncEndExc),
            2 => Some(RX_PULSE_SUBMODE_SEL::PosStartExcEndInc),
            3 => Some(RX_PULSE_SUBMODE_SEL::PosStartExcEndExc),
            4 => Some(RX_PULSE_SUBMODE_SEL::PosStartIncLenEnd),
            5 => Some(RX_PULSE_SUBMODE_SEL::PosStartExcLenEnd),
            6 => Some(RX_PULSE_SUBMODE_SEL::NegStartIncEndInc),
            7 => Some(RX_PULSE_SUBMODE_SEL::NegStartIncEndExc),
            8 => Some(RX_PULSE_SUBMODE_SEL::NegStartExcEndInc),
            9 => Some(RX_PULSE_SUBMODE_SEL::NegStartExcEndExc),
            10 => Some(RX_PULSE_SUBMODE_SEL::NegStartIncLenEnd),
            11 => Some(RX_PULSE_SUBMODE_SEL::NegStartExcLenEnd),
            _ => None,
        }
    }
    #[doc = "Positive pulse start (data included) and positive pulse end (data included)."]
    #[inline(always)]
    pub fn is_pos_start_inc_end_inc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::PosStartIncEndInc
    }
    #[doc = "Positive pulse start (data included) and positive pulse end (data excluded)."]
    #[inline(always)]
    pub fn is_pos_start_inc_end_exc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::PosStartIncEndExc
    }
    #[doc = "Positive pulse start (data excluded) and positive pulse end (data included)."]
    #[inline(always)]
    pub fn is_pos_start_exc_end_inc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::PosStartExcEndInc
    }
    #[doc = "Positive pulse start (data excluded) and positive pulse end (data excluded)."]
    #[inline(always)]
    pub fn is_pos_start_exc_end_exc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::PosStartExcEndExc
    }
    #[doc = "Positive pulse start (data included) and length end."]
    #[inline(always)]
    pub fn is_pos_start_inc_len_end(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::PosStartIncLenEnd
    }
    #[doc = "Positive pulse start (data excluded) and length end."]
    #[inline(always)]
    pub fn is_pos_start_exc_len_end(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::PosStartExcLenEnd
    }
    #[doc = "Negative pulse start (data included) and negative pulse end (data included)."]
    #[inline(always)]
    pub fn is_neg_start_inc_end_inc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::NegStartIncEndInc
    }
    #[doc = "Negative pulse start (data included) and negative pulse end (data excluded)."]
    #[inline(always)]
    pub fn is_neg_start_inc_end_exc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::NegStartIncEndExc
    }
    #[doc = "Negative pulse start (data excluded) and negative pulse end (data included)."]
    #[inline(always)]
    pub fn is_neg_start_exc_end_inc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::NegStartExcEndInc
    }
    #[doc = "Negative pulse start (data excluded) and negative pulse end (data excluded)."]
    #[inline(always)]
    pub fn is_neg_start_exc_end_exc(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::NegStartExcEndExc
    }
    #[doc = "Negative pulse start (data included) and length end."]
    #[inline(always)]
    pub fn is_neg_start_inc_len_end(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::NegStartIncLenEnd
    }
    #[doc = "Negative pulse start (data excluded) and length end."]
    #[inline(always)]
    pub fn is_neg_start_exc_len_end(&self) -> bool {
        *self == RX_PULSE_SUBMODE_SEL::NegStartExcLenEnd
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, RX_PULSE_SUBMODE_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Positive pulse start (data included) and positive pulse end (data included)."]
    #[inline(always)]
    pub fn pos_start_inc_end_inc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::PosStartIncEndInc)
    }
    #[doc = "Positive pulse start (data included) and positive pulse end (data excluded)."]
    #[inline(always)]
    pub fn pos_start_inc_end_exc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::PosStartIncEndExc)
    }
    #[doc = "Positive pulse start (data excluded) and positive pulse end (data included)."]
    #[inline(always)]
    pub fn pos_start_exc_end_inc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::PosStartExcEndInc)
    }
    #[doc = "Positive pulse start (data excluded) and positive pulse end (data excluded)."]
    #[inline(always)]
    pub fn pos_start_exc_end_exc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::PosStartExcEndExc)
    }
    #[doc = "Positive pulse start (data included) and length end."]
    #[inline(always)]
    pub fn pos_start_inc_len_end(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::PosStartIncLenEnd)
    }
    #[doc = "Positive pulse start (data excluded) and length end."]
    #[inline(always)]
    pub fn pos_start_exc_len_end(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::PosStartExcLenEnd)
    }
    #[doc = "Negative pulse start (data included) and negative pulse end (data included)."]
    #[inline(always)]
    pub fn neg_start_inc_end_inc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::NegStartIncEndInc)
    }
    #[doc = "Negative pulse start (data included) and negative pulse end (data excluded)."]
    #[inline(always)]
    pub fn neg_start_inc_end_exc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::NegStartIncEndExc)
    }
    #[doc = "Negative pulse start (data excluded) and negative pulse end (data included)."]
    #[inline(always)]
    pub fn neg_start_exc_end_inc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::NegStartExcEndInc)
    }
    #[doc = "Negative pulse start (data excluded) and negative pulse end (data excluded)."]
    #[inline(always)]
    pub fn neg_start_exc_end_exc(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::NegStartExcEndExc)
    }
    #[doc = "Negative pulse start (data included) and length end."]
    #[inline(always)]
    pub fn neg_start_inc_len_end(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::NegStartIncLenEnd)
    }
    #[doc = "Negative pulse start (data excluded) and length end."]
    #[inline(always)]
    pub fn neg_start_exc_len_end(self) -> &'a mut REG::W {
        self.variant(RX_PULSE_SUBMODE_SEL::NegStartExcLenEnd)
    }
}
#[doc = "Write 0 to sample data at high level of external enable signal. Write 1 to sample data at low level of external enable signal.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_LEVEL_SUBMODE_SEL {
    #[doc = "0: Sample data when external enable is high."]
    High = 0,
    #[doc = "1: Sample data when external enable is low."]
    Low  = 1,
}
impl From<RX_LEVEL_SUBMODE_SEL> for bool {
    #[inline(always)]
    fn from(variant: RX_LEVEL_SUBMODE_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_LEVEL_SUBMODE_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_LEVEL_SUBMODE_SEL {
        match self.bits {
            false => RX_LEVEL_SUBMODE_SEL::High,
            true => RX_LEVEL_SUBMODE_SEL::Low,
        }
    }
    #[doc = "Sample data when external enable is high."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == RX_LEVEL_SUBMODE_SEL::High
    }
    #[doc = "Sample data when external enable is low."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == RX_LEVEL_SUBMODE_SEL::Low
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_LEVEL_SUBMODE_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Sample data when external enable is high."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(RX_LEVEL_SUBMODE_SEL::High)
    }
    #[doc = "Sample data when external enable is low."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(RX_LEVEL_SUBMODE_SEL::Low)
    }
}
#[doc = "Rx data sampling mode selection. 000: external level enable mode 001: external pulse enable mode 010: internal software enable mode\n\nValue on reset: 0"]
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
#[doc = "Write 0 to enable sampling data on the rising edge of rx clock. Write 0 to enable sampling data on the falling edge of rx clock.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RX_CLK_EDGE_SEL {
    #[doc = "0: Do not invert RX input clock."]
    Normal = 0,
    #[doc = "1: Invert RX input clock."]
    Invert = 1,
}
impl From<RX_CLK_EDGE_SEL> for bool {
    #[inline(always)]
    fn from(variant: RX_CLK_EDGE_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RX_CLK_EDGE_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_CLK_EDGE_SEL {
        match self.bits {
            false => RX_CLK_EDGE_SEL::Normal,
            true => RX_CLK_EDGE_SEL::Invert,
        }
    }
    #[doc = "Do not invert RX input clock."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == RX_CLK_EDGE_SEL::Normal
    }
    #[doc = "Invert RX input clock."]
    #[inline(always)]
    pub fn is_invert(&self) -> bool {
        *self == RX_CLK_EDGE_SEL::Invert
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RX_CLK_EDGE_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Do not invert RX input clock."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut REG::W {
        self.variant(RX_CLK_EDGE_SEL::Normal)
    }
    #[doc = "Invert RX input clock."]
    #[inline(always)]
    pub fn invert(self) -> &'a mut REG::W {
        self.variant(RX_CLK_EDGE_SEL::Invert)
    }
}
#[doc = "Rx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_BUS_WID_SEL {
    #[doc = "0: 16-bit data bus."]
    Bits16 = 0,
    #[doc = "1: 8-bit data bus."]
    Bits8  = 1,
    #[doc = "2: 4-bit data bus."]
    Bits4  = 2,
    #[doc = "3: 2-bit data bus."]
    Bits2  = 3,
    #[doc = "4: 1-bit data bus."]
    Bits1  = 4,
}
impl From<RX_BUS_WID_SEL> for u8 {
    #[inline(always)]
    fn from(variant: RX_BUS_WID_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RX_BUS_WID_SEL {
    type Ux = u8;
}
impl crate::IsEnum for RX_BUS_WID_SEL {}
impl crate::FieldReader<RX_BUS_WID_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<RX_BUS_WID_SEL> {
        match self.bits {
            0 => Some(RX_BUS_WID_SEL::Bits16),
            1 => Some(RX_BUS_WID_SEL::Bits8),
            2 => Some(RX_BUS_WID_SEL::Bits4),
            3 => Some(RX_BUS_WID_SEL::Bits2),
            4 => Some(RX_BUS_WID_SEL::Bits1),
            _ => None,
        }
    }
    #[doc = "16-bit data bus."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits16
    }
    #[doc = "8-bit data bus."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits8
    }
    #[doc = "4-bit data bus."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits4
    }
    #[doc = "2-bit data bus."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits2
    }
    #[doc = "1-bit data bus."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits1
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, RX_BUS_WID_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "16-bit data bus."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits16)
    }
    #[doc = "8-bit data bus."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits8)
    }
    #[doc = "4-bit data bus."]
    #[inline(always)]
    pub fn bits4(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits4)
    }
    #[doc = "2-bit data bus."]
    #[inline(always)]
    pub fn bits2(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits2)
    }
    #[doc = "1-bit data bus."]
    #[inline(always)]
    pub fn bits1(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits1)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Write 0 to select eof generated manchnism by configured data byte length. Write 1 to select eof generated manchnism by external enable signal."]
    #[inline(always)]
    pub fn rx_eof_gen_sel(&self) -> crate::BitReader<RX_EOF_GEN_SEL> {
        <crate::BitReader<RX_EOF_GEN_SEL>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to start rx global data sampling."]
    #[inline(always)]
    pub fn rx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:17 - Configures rx receieved data byte length."]
    #[inline(always)]
    pub fn rx_data_bytelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0xffff) as u16)
    }
    #[doc = "Bit 18 - Write 1 to enable software data sampling."]
    #[inline(always)]
    pub fn rx_sw_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:22 - Pulse submode selection. 0000: positive pulse start(data bit included) && positive pulse end(data bit included) 0001: positive pulse start(data bit included) && positive pulse end (data bit excluded) 0010: positive pulse start(data bit excluded) && positive pulse end (data bit included) 0011: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 0100: positive pulse start(data bit included) && length end 0101: positive pulse start(data bit excluded) && length end 0110: negative pulse start(data bit included) && negative pulse end(data bit included) 0111: negative pulse start(data bit included) && negative pulse end (data bit excluded) 1000: negative pulse start(data bit excluded) && negative pulse end (data bit included) 1001: negative pulse start(data bit excluded) && negative pulse end (data bit excluded) 1010: negative pulse start(data bit included) && length end 1011: negative pulse start(data bit excluded) && length end"]
    #[inline(always)]
    pub fn rx_pulse_submode_sel(&self) -> crate::FieldReader<RX_PULSE_SUBMODE_SEL> {
        <crate::FieldReader<RX_PULSE_SUBMODE_SEL>>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bit 23 - Write 0 to sample data at high level of external enable signal. Write 1 to sample data at low level of external enable signal."]
    #[inline(always)]
    pub fn rx_level_submode_sel(&self) -> crate::BitReader<RX_LEVEL_SUBMODE_SEL> {
        <crate::BitReader<RX_LEVEL_SUBMODE_SEL>>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25 - Rx data sampling mode selection. 000: external level enable mode 001: external pulse enable mode 010: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(&self) -> crate::FieldReader<RX_SMP_MODE_SEL> {
        <crate::FieldReader<RX_SMP_MODE_SEL>>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Write 0 to enable sampling data on the rising edge of rx clock. Write 0 to enable sampling data on the falling edge of rx clock."]
    #[inline(always)]
    pub fn rx_clk_edge_sel(&self) -> crate::BitReader<RX_CLK_EDGE_SEL> {
        <crate::BitReader<RX_CLK_EDGE_SEL>>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Write 0 to pack bits into 1byte from MSB when data bus width is 4/2/1 bits. Write 0 to pack bits into 1byte from LSB when data bus width is 4/2/1 bits."]
    #[inline(always)]
    pub fn rx_bit_pack_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:30 - Rx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits"]
    #[inline(always)]
    pub fn rx_bus_wid_sel(&self) -> crate::FieldReader<RX_BUS_WID_SEL> {
        <crate::FieldReader<RX_BUS_WID_SEL>>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - Write 1 to enable soft reset of async fifo in rx module."]
    #[inline(always)]
    pub fn rx_fifo_srst(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Write 0 to select eof generated manchnism by configured data byte length. Write 1 to select eof generated manchnism by external enable signal."]
    #[inline(always)]
    pub fn rx_eof_gen_sel(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC, RX_EOF_GEN_SEL> {
        <crate::BitWriter<'_, RX_CFG0_SPEC, RX_EOF_GEN_SEL>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to start rx global data sampling."]
    #[inline(always)]
    pub fn rx_start(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:17 - Configures rx receieved data byte length."]
    #[inline(always)]
    pub fn rx_data_bytelen(&mut self) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 16, u16>>::new(self, 2)
    }
    #[doc = "Bit 18 - Write 1 to enable software data sampling."]
    #[inline(always)]
    pub fn rx_sw_en(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:22 - Pulse submode selection. 0000: positive pulse start(data bit included) && positive pulse end(data bit included) 0001: positive pulse start(data bit included) && positive pulse end (data bit excluded) 0010: positive pulse start(data bit excluded) && positive pulse end (data bit included) 0011: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 0100: positive pulse start(data bit included) && length end 0101: positive pulse start(data bit excluded) && length end 0110: negative pulse start(data bit included) && negative pulse end(data bit included) 0111: negative pulse start(data bit included) && negative pulse end (data bit excluded) 1000: negative pulse start(data bit excluded) && negative pulse end (data bit included) 1001: negative pulse start(data bit excluded) && negative pulse end (data bit excluded) 1010: negative pulse start(data bit included) && length end 1011: negative pulse start(data bit excluded) && length end"]
    #[inline(always)]
    pub fn rx_pulse_submode_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 4, RX_PULSE_SUBMODE_SEL> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 4, RX_PULSE_SUBMODE_SEL>>::new(self, 19)
    }
    #[doc = "Bit 23 - Write 0 to sample data at high level of external enable signal. Write 1 to sample data at low level of external enable signal."]
    #[inline(always)]
    pub fn rx_level_submode_sel(
        &mut self,
    ) -> crate::BitWriter<'_, RX_CFG0_SPEC, RX_LEVEL_SUBMODE_SEL> {
        <crate::BitWriter<'_, RX_CFG0_SPEC, RX_LEVEL_SUBMODE_SEL>>::new(self, 23)
    }
    #[doc = "Bits 24:25 - Rx data sampling mode selection. 000: external level enable mode 001: external pulse enable mode 010: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(&mut self) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 2, RX_SMP_MODE_SEL> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 2, RX_SMP_MODE_SEL>>::new(self, 24)
    }
    #[doc = "Bit 26 - Write 0 to enable sampling data on the rising edge of rx clock. Write 0 to enable sampling data on the falling edge of rx clock."]
    #[inline(always)]
    pub fn rx_clk_edge_sel(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC, RX_CLK_EDGE_SEL> {
        <crate::BitWriter<'_, RX_CFG0_SPEC, RX_CLK_EDGE_SEL>>::new(self, 26)
    }
    #[doc = "Bit 27 - Write 0 to pack bits into 1byte from MSB when data bus width is 4/2/1 bits. Write 0 to pack bits into 1byte from LSB when data bus width is 4/2/1 bits."]
    #[inline(always)]
    pub fn rx_bit_pack_order(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:30 - Rx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits"]
    #[inline(always)]
    pub fn rx_bus_wid_sel(&mut self) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 3, RX_BUS_WID_SEL> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 3, RX_BUS_WID_SEL>>::new(self, 28)
    }
    #[doc = "Bit 31 - Write 1 to enable soft reset of async fifo in rx module."]
    #[inline(always)]
    pub fn rx_fifo_srst(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 31)
    }
}
#[doc = "`RX_CFG0` register"]
pub struct RX_CFG0_SPEC;
unsafe impl crate::RegisterSpec for RX_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
