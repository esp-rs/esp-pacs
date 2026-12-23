#[doc = "Register `TX_DATA_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_DATA_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Write 1 to invert bit order of one byte sent from TX_FIFO to IO data.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BIT_PACK_ORDER {
    #[doc = "0: Unpack bits LSB first."]
    LsbFirst = 0,
    #[doc = "1: Unpack bits MSB first."]
    MsbFirst = 1,
}
impl From<BIT_PACK_ORDER> for bool {
    #[inline(always)]
    fn from(variant: BIT_PACK_ORDER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<BIT_PACK_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BIT_PACK_ORDER {
        match self.bits {
            false => BIT_PACK_ORDER::LsbFirst,
            true => BIT_PACK_ORDER::MsbFirst,
        }
    }
    #[doc = "Unpack bits LSB first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == BIT_PACK_ORDER::LsbFirst
    }
    #[doc = "Unpack bits MSB first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == BIT_PACK_ORDER::MsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, BIT_PACK_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Unpack bits LSB first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(BIT_PACK_ORDER::LsbFirst)
    }
    #[doc = "Unpack bits MSB first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(BIT_PACK_ORDER::MsbFirst)
    }
}
#[doc = "Configures the txd bus width. 0: bus width is 1. 1: bus width is 2. 2: bus width is 4. 3: bus width is 8.\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BUS_WIDTH {
    #[doc = "0: 1-bit bus width."]
    Bits1  = 0,
    #[doc = "1: 2-bit bus width."]
    Bits2  = 1,
    #[doc = "2: 4-bit bus width."]
    Bits4  = 2,
    #[doc = "3: 8-bit bus width."]
    Bits8  = 3,
    #[doc = "4: 16-bit bus width."]
    Bits16 = 4,
}
impl From<BUS_WIDTH> for u8 {
    #[inline(always)]
    fn from(variant: BUS_WIDTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BUS_WIDTH {
    type Ux = u8;
}
impl crate::IsEnum for BUS_WIDTH {}
impl crate::FieldReader<BUS_WIDTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<BUS_WIDTH> {
        match self.bits {
            0 => Some(BUS_WIDTH::Bits1),
            1 => Some(BUS_WIDTH::Bits2),
            2 => Some(BUS_WIDTH::Bits4),
            3 => Some(BUS_WIDTH::Bits8),
            4 => Some(BUS_WIDTH::Bits16),
            _ => None,
        }
    }
    #[doc = "1-bit bus width."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == BUS_WIDTH::Bits1
    }
    #[doc = "2-bit bus width."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == BUS_WIDTH::Bits2
    }
    #[doc = "4-bit bus width."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == BUS_WIDTH::Bits4
    }
    #[doc = "8-bit bus width."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == BUS_WIDTH::Bits8
    }
    #[doc = "16-bit bus width."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == BUS_WIDTH::Bits16
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, BUS_WIDTH>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "1-bit bus width."]
    #[inline(always)]
    pub fn bits1(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits1)
    }
    #[doc = "2-bit bus width."]
    #[inline(always)]
    pub fn bits2(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits2)
    }
    #[doc = "4-bit bus width."]
    #[inline(always)]
    pub fn bits4(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits4)
    }
    #[doc = "8-bit bus width."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits8)
    }
    #[doc = "16-bit bus width."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits16)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 9:27 - Configures expected byte number of sent data."]
    #[inline(always)]
    pub fn tx_bitlen(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 9) & 0x0007_ffff)
    }
    #[doc = "Bit 28 - Write 1 to invert bit order of one byte sent from TX_FIFO to IO data."]
    #[inline(always)]
    pub fn tx_data_order_inv(&self) -> crate::BitReader<BIT_PACK_ORDER> {
        <crate::BitReader<BIT_PACK_ORDER>>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:31 - Configures the txd bus width. 0: bus width is 1. 1: bus width is 2. 2: bus width is 4. 3: bus width is 8."]
    #[inline(always)]
    pub fn tx_bus_wid_sel(&self) -> crate::FieldReader<BUS_WIDTH> {
        <crate::FieldReader<BUS_WIDTH>>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 9:27 - Configures expected byte number of sent data."]
    #[inline(always)]
    pub fn tx_bitlen(&mut self) -> crate::FieldWriter<'_, TX_DATA_CFG_SPEC, 19, u32> {
        <crate::FieldWriter<'_, TX_DATA_CFG_SPEC, 19, u32>>::new(self, 9)
    }
    #[doc = "Bit 28 - Write 1 to invert bit order of one byte sent from TX_FIFO to IO data."]
    #[inline(always)]
    pub fn tx_data_order_inv(&mut self) -> crate::BitWriter<'_, TX_DATA_CFG_SPEC, BIT_PACK_ORDER> {
        <crate::BitWriter<'_, TX_DATA_CFG_SPEC, BIT_PACK_ORDER>>::new(self, 28)
    }
    #[doc = "Bits 29:31 - Configures the txd bus width. 0: bus width is 1. 1: bus width is 2. 2: bus width is 4. 3: bus width is 8."]
    #[inline(always)]
    pub fn tx_bus_wid_sel(&mut self) -> crate::FieldWriter<'_, TX_DATA_CFG_SPEC, 3, BUS_WIDTH> {
        <crate::FieldWriter<'_, TX_DATA_CFG_SPEC, 3, BUS_WIDTH>>::new(self, 29)
    }
}
#[doc = "`TX_DATA_CFG` register"]
pub struct TX_DATA_CFG_SPEC;
unsafe impl crate::RegisterSpec for TX_DATA_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6000_0000;
}
