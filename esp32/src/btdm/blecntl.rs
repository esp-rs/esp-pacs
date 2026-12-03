#[doc = "Register `BLECNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLECNTL` writer"]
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
    #[doc = "Bits 0:2 - Max number of bit errors allowed to recognize a syncword"]
    #[inline(always)]
    pub fn syncerr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:7 - Default RX window size in μs"]
    #[inline(always)]
    pub fn rxwinszdef(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - RW-BLE Core Exchange table pre-fetch mechanism enable"]
    #[inline(always)]
    pub fn rwble_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Filter to only correctly received packets"]
    #[inline(always)]
    pub fn advertfilt_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 16 - Hop remapping algorithm disable"]
    #[inline(always)]
    pub fn hop_remap_dsb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - If enabled, CRC is removed from stream, when disabled, CRC is appended for user check"]
    #[inline(always)]
    pub fn crc_dsb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Whitening disable"]
    #[inline(always)]
    pub fn whit_dsb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Encryption and decryption disable"]
    #[inline(always)]
    pub fn crypt_dsb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Acknowledge scheme disable"]
    #[inline(always)]
    pub fn nesn_dsb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Sequence number disable"]
    #[inline(always)]
    pub fn sn_dsb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - More data bit disable (0=Normal operation, 1=Allow a one Tx/Rx exchange whatever the MD bits are)"]
    #[inline(always)]
    pub fn md_dsb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24 - Abort the current scan window"]
    #[inline(always)]
    pub fn scan_abort(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Abort the current advertising event"]
    #[inline(always)]
    pub fn advert_abort(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Abort the current RF test"]
    #[inline(always)]
    pub fn rftest_abort(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - Force a software interrupt"]
    #[inline(always)]
    pub fn swint_req(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Reset of the complete register block"]
    #[inline(always)]
    pub fn reg_soft_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Master timing generator reset"]
    #[inline(always)]
    pub fn master_tgsoft_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Reset the complete BLE Core except registers and timing generator (Master state machine reset)"]
    #[inline(always)]
    pub fn master_soft_rst(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:2 - Max number of bit errors allowed to recognize a syncword"]
    #[inline(always)]
    pub fn syncerr(&mut self) -> crate::FieldWriter<'_, BLECNTL_SPEC, 3> {
        <crate::FieldWriter<'_, BLECNTL_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Default RX window size in μs"]
    #[inline(always)]
    pub fn rxwinszdef(&mut self) -> crate::FieldWriter<'_, BLECNTL_SPEC, 4> {
        <crate::FieldWriter<'_, BLECNTL_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8 - RW-BLE Core Exchange table pre-fetch mechanism enable"]
    #[inline(always)]
    pub fn rwble_en(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Filter to only correctly received packets"]
    #[inline(always)]
    pub fn advertfilt_en(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 16 - Hop remapping algorithm disable"]
    #[inline(always)]
    pub fn hop_remap_dsb(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - If enabled, CRC is removed from stream, when disabled, CRC is appended for user check"]
    #[inline(always)]
    pub fn crc_dsb(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Whitening disable"]
    #[inline(always)]
    pub fn whit_dsb(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Encryption and decryption disable"]
    #[inline(always)]
    pub fn crypt_dsb(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Acknowledge scheme disable"]
    #[inline(always)]
    pub fn nesn_dsb(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Sequence number disable"]
    #[inline(always)]
    pub fn sn_dsb(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - More data bit disable (0=Normal operation, 1=Allow a one Tx/Rx exchange whatever the MD bits are)"]
    #[inline(always)]
    pub fn md_dsb(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 24 - Abort the current scan window"]
    #[inline(always)]
    pub fn scan_abort(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Abort the current advertising event"]
    #[inline(always)]
    pub fn advert_abort(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Abort the current RF test"]
    #[inline(always)]
    pub fn rftest_abort(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 28 - Force a software interrupt"]
    #[inline(always)]
    pub fn swint_req(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Reset of the complete register block"]
    #[inline(always)]
    pub fn reg_soft_rst(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Master timing generator reset"]
    #[inline(always)]
    pub fn master_tgsoft_rst(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Reset the complete BLE Core except registers and timing generator (Master state machine reset)"]
    #[inline(always)]
    pub fn master_soft_rst(&mut self) -> crate::BitWriter<'_, BLECNTL_SPEC> {
        <crate::BitWriter<'_, BLECNTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`BLECNTL` register"]
pub struct BLECNTL_SPEC;
unsafe impl crate::RegisterSpec for BLECNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
