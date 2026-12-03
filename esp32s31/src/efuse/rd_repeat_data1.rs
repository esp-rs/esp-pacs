#[doc = "Register `RD_REPEAT_DATA1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_REPEAT_DATA1` writer"]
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
    #[doc = "Bit 0 - Represents the control of key manager random number switch cycle. 0: control by register. 1: 8 km clk cycles. 2: 16 km cycles. 3: 32 km cycles"]
    #[inline(always)]
    pub fn km_rnd_switch_cycle(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rd_reserve_0_65(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:6 - Represents whether the deploy mode of key manager is disable or not. \\\\ 1: disabled \\\\ 0: enabled.\\\\ bit 0: ecsda, bit 1: flash & spi boot srambler, bit2: hmac & aes, bit3: ds & rma nonce, bit4: psram"]
    #[inline(always)]
    pub fn km_disable_deploy_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x1f) as u8)
    }
    #[doc = "Bits 7:11 - Represents whether corresponding key can only be deployed once. 1 is true, 0 is false. \\\\ 0: ecsda\\\\ 1: flash & spi boot srambler\\\\ 2: hmac & aes\\\\ 3: ds & rma nonce\\\\ 4: psram\\\\"]
    #[inline(always)]
    pub fn km_deploy_only_once(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bits 12:16 - Represents whether corresponding key must come from key manager. 1 is true, 0 is false.\\\\ 0: ecsda\\\\ 1: flash\\\\ 2: reserved\\\\ 3: reserved\\\\ 4: psram\\\\"]
    #[inline(always)]
    pub fn force_use_key_manager_key(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x1f) as u8)
    }
    #[doc = "Bit 17 - Represents whether to disable software written init key, and force use efuse_init_key."]
    #[inline(always)]
    pub fn force_disable_sw_init_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Represents whether to configure flash encryption use xts-128 key. else use xts-256 key. \\\\ 0: 128-bit key \\\\ 1: 256-bit key\\\\"]
    #[inline(always)]
    pub fn km_xts_key_length_256(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Represents the threshold level of the RTC watchdog STG0 timeout.\\\\0: Original threshold configuration value of STG0 *2 \\\\1: Original threshold configuration value of STG0 *4 \\\\2: Original threshold configuration value of STG0 *8 \\\\3: Original threshold configuration value of STG0 *16 \\\\"]
    #[inline(always)]
    pub fn wdt_delay_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Represents whether to disable all the SM crypto functions, including SM2, SM3.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_sm_crypt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:23 - Represents whether SPI boot encrypt/decrypt is disabled or enabled.\\\\ Odd number of 1: enabled\\\\ Even number of 1: disabled\\\\"]
    #[inline(always)]
    pub fn spi_boot_crypt_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 7) as u8)
    }
    #[doc = "Bit 24 - Represents whether revoking first secure boot key is enabled or disabled.\\\\ 1: enabled\\\\ 0: disabled\\\\"]
    #[inline(always)]
    pub fn secure_boot_key_revoke0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Represents whether revoking second secure boot key is enabled or disabled.\\\\ 1: enabled\\\\ 0: disabled\\\\"]
    #[inline(always)]
    pub fn secure_boot_key_revoke1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents whether revoking third secure boot key is enabled or disabled.\\\\ 1: enabled\\\\ 0: disabled\\\\"]
    #[inline(always)]
    pub fn secure_boot_key_revoke2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:31"]
    #[inline(always)]
    pub fn rd_reserve_0_91(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn rd_reserve_0_65(&mut self) -> crate::BitWriter<'_, RD_REPEAT_DATA1_SPEC> {
        <crate::BitWriter<'_, RD_REPEAT_DATA1_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 27:31"]
    #[inline(always)]
    pub fn rd_reserve_0_91(&mut self) -> crate::FieldWriter<'_, RD_REPEAT_DATA1_SPEC, 5> {
        <crate::FieldWriter<'_, RD_REPEAT_DATA1_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`RD_REPEAT_DATA1` register"]
pub struct RD_REPEAT_DATA1_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
