#[doc = "Register `RD_REPEAT_DATA2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - Represents the pseudo round level of xts-aes anti-dpa attack.\\\\ 3: High.\\\\ 2: Moderate 1. Low\\\\ 0: Disabled\\\\"]
    #[inline(always)]
    pub fn xts_dpa_pseudo_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Represents whether xts-aes anti-dpa attack clock is enabled.\\\\ 1. Enable.\\\\ 0: Disable.\\\\"]
    #[inline(always)]
    pub fn xts_dpa_clk_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents whether to force ecc to use const-time calculation mode. \\\\ 1: Enable. \\\\ 0: Disable."]
    #[inline(always)]
    pub fn ecc_force_const_time(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents if the chip supports ECDSA P384"]
    #[inline(always)]
    pub fn ecdsa_p384_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents whether secure boot is enabled or disabled.\\\\ 1: enabled\\\\ 0: disabled\\\\"]
    #[inline(always)]
    pub fn secure_boot_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents whether revoking aggressive secure boot is enabled or disabled.\\\\ 1: enabled.\\\\ 0: disabled\\\\"]
    #[inline(always)]
    pub fn secure_boot_aggressive_revoke(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:11 - Represents whether the new key deployment of key manager is disabled. \\\\Bit0: Represents whether the new ECDSA key deployment is disabled\\\\0: Enabled\\\\1: Disabled\\\\Bit1: Represents whether the new XTS-AES (flash and PSRAM) key deployment is disabled\\\\0: Enabled\\\\1: Disabled\\\\Bit2: Represents whether the new HMAC key deployment is disabled\\\\0: Enabled\\\\1: Disabled\\\\Bit3: Represents whether the new DS key deployment is disabled\\\\0: Enabled\\\\1: Disabled\\\\"]
    #[inline(always)]
    pub fn km_disable_deploy_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bits 12:13 - Represents the cycle at which the Key Manager switches random numbers.\\\\0: Controlled by the \\hyperref\\[fielddesc:KEYMNGRNDSWITCHCYCLE\\]{KEYMNG\\_RND\\_SWITCH\\_CYCLE} register. For more information, please refer to Chapter \\ref{mod:keymng} \\textit{\nameref{mod:keymng}}\\\\1: 8 Key Manager clock cycles\\\\2: 16 Key Manager clock cycles\\\\3: 32 Key Manager clock cycles\\\\"]
    #[inline(always)]
    pub fn km_rnd_switch_cycle(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:18 - Represents whether the corresponding key can be deployed only once.\\\\Bit0: Represents whether the ECDSA key can be deployed only once\\\\0: The key can be deployed multiple times\\\\1: The key can be deployed only once\\\\Bit1: Represents whether the XTS-AES (flash and PSRAM) key can be deployed only once\\\\0: The key can be deployed multiple times\\\\1: The key can be deployed only once\\\\Bit2: Represents whether the HMAC key can be deployed only once\\\\0: The key can be deployed multiple times\\\\1: The key can be deployed only once\\\\Bit3: Represents whether the DS key can be deployed only once\\\\0: The key can be deployed multiple times\\\\1: The key can be deployed only once\\\\"]
    #[inline(always)]
    pub fn km_deploy_only_once(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0x1f) as u8)
    }
    #[doc = "Bits 19:23 - Represents whether the corresponding key must come from Key Manager. \\\\Bit0: Represents whether the ECDSA key must come from Key Manager.\\\\0: The key does not need to come from Key Manager\\\\1: The key must come from Key Manager\\\\Bit1: Represents whether the XTS-AES (flash and PSRAM) key must come from Key Manager.\\\\0: The key does not need to come from Key Manager\\\\1: The key must come from Key Manager\\\\Bit2: Represents whether the HMAC key must come from Key Manager.\\\\0: The key does not need to come from Key Manager\\\\1: The key must come from Key Manager\\\\Bit3: Represents whether the DS key must come from Key Manager.\\\\0: The key does not need to come from Key Manager\\\\1: The key must come from Key Manager\\\\"]
    #[inline(always)]
    pub fn force_use_key_manager_key(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x1f) as u8)
    }
    #[doc = "Bit 24 - Represents whether to disable the use of the initialization key written by software and instead force use efuse\\_init\\_key.\\\\0: Enable\\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn force_disable_sw_init_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Represents which key flash encryption uses.\\\\0: XTS-AES-256 key\\\\1: XTS-AES-128 key\\\\"]
    #[inline(always)]
    pub fn km_xts_key_length_256(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents whether the keys in the Key Manager are locked after deployment.\\\\0: Not locked\\\\1: Locked\\\\"]
    #[inline(always)]
    pub fn lock_km_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:29 - Represents the flash waiting time after power-up, in unit of ms. When the value less than 15, the waiting time is the programmed value. Otherwise, the waiting time is 2 times the programmed value."]
    #[inline(always)]
    pub fn flash_tpuw(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bit 31 - Represents whether Download mode is disabled or enabled.\\\\ 1: disabled\\\\ 0: enabled\\\\"]
    #[inline(always)]
    pub fn dis_download_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`RD_REPEAT_DATA2` register"]
pub struct RD_REPEAT_DATA2_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
