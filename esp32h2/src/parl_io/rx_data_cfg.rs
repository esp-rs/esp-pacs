#[doc = "Register `RX_DATA_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_DATA_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this bit to invert bit order of one byte sent from RX_FIFO to DMA.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BIT_PACK_ORDER {
    #[doc = "0: Pack bits LSB first."]
    LsbFirst = 0,
    #[doc = "1: Pack bits MSB first."]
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
    #[doc = "Pack bits LSB first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == BIT_PACK_ORDER::LsbFirst
    }
    #[doc = "Pack bits MSB first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == BIT_PACK_ORDER::MsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, BIT_PACK_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Pack bits LSB first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(BIT_PACK_ORDER::LsbFirst)
    }
    #[doc = "Pack bits MSB first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(BIT_PACK_ORDER::MsbFirst)
    }
}
#[doc = "Configures the rxd bus width. 3'd0: bus width is 1. 3'd1: bus width is 2. 3'd2: bus width is 4. 3'd3: bus width is 8.\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_BUS_WID_SEL {
    #[doc = "0: 1-bit data bus."]
    Bits1 = 0,
    #[doc = "1: 2-bit data bus."]
    Bits2 = 1,
    #[doc = "2: 4-bit data bus."]
    Bits4 = 2,
    #[doc = "3: 8-bit data bus."]
    Bits8 = 3,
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
            0 => Some(RX_BUS_WID_SEL::Bits1),
            1 => Some(RX_BUS_WID_SEL::Bits2),
            2 => Some(RX_BUS_WID_SEL::Bits4),
            3 => Some(RX_BUS_WID_SEL::Bits8),
            _ => None,
        }
    }
    #[doc = "1-bit data bus."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits1
    }
    #[doc = "2-bit data bus."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits2
    }
    #[doc = "4-bit data bus."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits4
    }
    #[doc = "8-bit data bus."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == RX_BUS_WID_SEL::Bits8
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, RX_BUS_WID_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "1-bit data bus."]
    #[inline(always)]
    pub fn bits1(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits1)
    }
    #[doc = "2-bit data bus."]
    #[inline(always)]
    pub fn bits2(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits2)
    }
    #[doc = "4-bit data bus."]
    #[inline(always)]
    pub fn bits4(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits4)
    }
    #[doc = "8-bit data bus."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(RX_BUS_WID_SEL::Bits8)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 9:27 - Configures expected byte number of received data."]
    #[inline(always)]
    pub fn rx_bitlen(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 9) & 0x0007_ffff)
    }
    #[doc = "Bit 28 - Set this bit to invert bit order of one byte sent from RX_FIFO to DMA."]
    #[inline(always)]
    pub fn rx_data_order_inv(&self) -> crate::BitReader<BIT_PACK_ORDER> {
        <crate::BitReader<BIT_PACK_ORDER>>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:31 - Configures the rxd bus width. 3'd0: bus width is 1. 3'd1: bus width is 2. 3'd2: bus width is 4. 3'd3: bus width is 8."]
    #[inline(always)]
    pub fn rx_bus_wid_sel(&self) -> crate::FieldReader<RX_BUS_WID_SEL> {
        <crate::FieldReader<RX_BUS_WID_SEL>>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 9:27 - Configures expected byte number of received data."]
    #[inline(always)]
    pub fn rx_bitlen(&mut self) -> crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 19, u32> {
        <crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 19, u32>>::new(self, 9)
    }
    #[doc = "Bit 28 - Set this bit to invert bit order of one byte sent from RX_FIFO to DMA."]
    #[inline(always)]
    pub fn rx_data_order_inv(&mut self) -> crate::BitWriter<'_, RX_DATA_CFG_SPEC, BIT_PACK_ORDER> {
        <crate::BitWriter<'_, RX_DATA_CFG_SPEC, BIT_PACK_ORDER>>::new(self, 28)
    }
    #[doc = "Bits 29:31 - Configures the rxd bus width. 3'd0: bus width is 1. 3'd1: bus width is 2. 3'd2: bus width is 4. 3'd3: bus width is 8."]
    #[inline(always)]
    pub fn rx_bus_wid_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 3, RX_BUS_WID_SEL> {
        <crate::FieldWriter<'_, RX_DATA_CFG_SPEC, 3, RX_BUS_WID_SEL>>::new(self, 29)
    }
}
#[doc = "`RX_DATA_CFG` register"]
pub struct RX_DATA_CFG_SPEC;
unsafe impl crate::RegisterSpec for RX_DATA_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6000_0000;
}
