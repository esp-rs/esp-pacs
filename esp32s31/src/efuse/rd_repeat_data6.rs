#[doc = "Register `RD_REPEAT_DATA6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_REPEAT_DATA6` writer"]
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
    #[doc = "Bits 0:2 - Represents the number of times the RMA session has been entered."]
    #[inline(always)]
    pub fn rma_session_counter(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:4 - Represents whether random number NONCE is used in RMA and whether the KM module is used to generate the NONCE\\\\. 2'bx0: No NONCE\\\\ 2'b1x: Use KM generate NONCE.\\\\"]
    #[inline(always)]
    pub fn rma_nonce_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - Represents whether HUK_info is selected as the source for calculating CHIP_info in RMA.\\\\1: use HUK_info\\\\ 0: use UNIQ_id\\\\"]
    #[inline(always)]
    pub fn rma_chip_info_source(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents whether disable FAST_VEF in RMA session.\\\\1: disable\\\\0: enable\\\\"]
    #[inline(always)]
    pub fn rma_disable_fast_vef(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents whether to enable PVT power glitch monitor function.\\\\1:Enable. \\\\0:Disable"]
    #[inline(always)]
    pub fn pvt_0_glitch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Use to configure glitch mode"]
    #[inline(always)]
    pub fn pvt_0_glitch_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Represents whether to enable PVT power glitch monitor function.\\\\1:Enable. \\\\0:Disable"]
    #[inline(always)]
    pub fn pvt_1_glitch_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - Use to configure glitch mode"]
    #[inline(always)]
    pub fn pvt_1_glitch_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13 - FLASH power select.\\\\ 1'b1: use 3.3V\\\\1'b0: use 1.8V"]
    #[inline(always)]
    pub fn pmu_flash_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - FLASH power select enable signal. 1'b1 : validates EFUSE_PMU_FLASH_POWER_SEL 1'b0: invalidates EFUSE_PMU_FLASH_POWER_SEL"]
    #[inline(always)]
    pub fn pmu_flash_power_sel_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:18 - set these bit enable power glitch enable"]
    #[inline(always)]
    pub fn power_glitch_en(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x0f) as u8)
    }
    #[doc = "Bit 19 - Represents whether to enable XTS-AES shadow core countermeasure against fault injection attacks. \\\\ 0: Disabled\\\\ 1: Enabled\\\\"]
    #[inline(always)]
    pub fn ena_xts_shadow(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents whether to enable ciphertext scrambler for external memory . \\\\ 0: Disabled\\\\ 1: Enabled\\\\"]
    #[inline(always)]
    pub fn ena_spi_boot_crypt_scrambler(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Represents which Crypto peripheral is selected for renabling JTAG. \\\\ 0: RMA\\\\ 1: HMAC\\\\"]
    #[inline(always)]
    pub fn re_enable_jtag_source(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:31"]
    #[inline(always)]
    pub fn rd_reserve_0_246(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 22:31"]
    #[inline(always)]
    pub fn rd_reserve_0_246(&mut self) -> crate::FieldWriter<'_, RD_REPEAT_DATA6_SPEC, 10, u16> {
        <crate::FieldWriter<'_, RD_REPEAT_DATA6_SPEC, 10, u16>>::new(self, 22)
    }
}
#[doc = "`RD_REPEAT_DATA6` register"]
pub struct RD_REPEAT_DATA6_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
