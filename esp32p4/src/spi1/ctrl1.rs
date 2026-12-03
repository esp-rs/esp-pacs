#[doc = "Register `CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL1` writer"]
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
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on."]
    #[inline(always)]
    pub fn clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:11 - After RES/DP/HPM command is sent, SPI1 waits (SPI_MEM_CS_HOLD_DELAY_RES\\[9:0\\] * 512) SPI_CLK cycles."]
    #[inline(always)]
    pub fn cs_hold_dly_res(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x03ff) as u16)
    }
    #[doc = "Bits 12:20 - After PER command is sent, SPI1 waits (SPI_MEM_CS_HOLD_DLY_PER\\[8:0\\] * 128) SPI_CLK cycles."]
    #[inline(always)]
    pub fn cs_hold_dly_per(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x01ff) as u16)
    }
    #[doc = "Bit 23 - 1: use SPI_MEM_CS_HOLD_DLY_PER for per, use SPI_MEM_CS_HOLD_DELAY_RES for pes/dp/hpm . 0: use SPI_MEM_CS_HOLD_DELAY_RES for pes/dp/hpm/per ."]
    #[inline(always)]
    pub fn cs_hold_dly_per_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - SPI clock mode bits. 0: SPI clock is off when CS inactive 1: SPI clock is delayed one cycle after CS inactive 2: SPI clock is delayed two cycles after CS inactive 3: SPI clock is alwasy on."]
    #[inline(always)]
    pub fn clk_mode(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 2> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:11 - After RES/DP/HPM command is sent, SPI1 waits (SPI_MEM_CS_HOLD_DELAY_RES\\[9:0\\] * 512) SPI_CLK cycles."]
    #[inline(always)]
    pub fn cs_hold_dly_res(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 10, u16>>::new(self, 2)
    }
    #[doc = "Bits 12:20 - After PER command is sent, SPI1 waits (SPI_MEM_CS_HOLD_DLY_PER\\[8:0\\] * 128) SPI_CLK cycles."]
    #[inline(always)]
    pub fn cs_hold_dly_per(&mut self) -> crate::FieldWriter<'_, CTRL1_SPEC, 9, u16> {
        <crate::FieldWriter<'_, CTRL1_SPEC, 9, u16>>::new(self, 12)
    }
    #[doc = "Bit 23 - 1: use SPI_MEM_CS_HOLD_DLY_PER for per, use SPI_MEM_CS_HOLD_DELAY_RES for pes/dp/hpm . 0: use SPI_MEM_CS_HOLD_DELAY_RES for pes/dp/hpm/per ."]
    #[inline(always)]
    pub fn cs_hold_dly_per_en(&mut self) -> crate::BitWriter<'_, CTRL1_SPEC> {
        <crate::BitWriter<'_, CTRL1_SPEC>>::new(self, 23)
    }
}
#[doc = "`CTRL1` register"]
pub struct CTRL1_SPEC;
unsafe impl crate::RegisterSpec for CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x001f_fffc;
}
