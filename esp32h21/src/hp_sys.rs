#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - EXTERNAL DEVICE ENCRYPTION/DECRYPTION configuration register"]
    #[inline(always)]
    pub const fn external_device_encrypt_decrypt_control(
        self,
    ) -> EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL {
        unsafe {
            <EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL>::from_ptr(self.ptr.wrapping_add(0).cast())
        }
    }
    #[doc = "0x04 - HP memory usage configuration register"]
    #[inline(always)]
    pub const fn sram_usage_conf(self) -> SRAM_USAGE_CONF {
        unsafe { <SRAM_USAGE_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - HP anti-DPA security configuration register"]
    #[inline(always)]
    pub const fn sec_dpa_conf(self) -> SEC_DPA_CONF {
        unsafe { <SEC_DPA_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - CPU_PERI_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn cpu_peri_timeout_conf(self) -> CPU_PERI_TIMEOUT_CONF {
        unsafe { <CPU_PERI_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - CPU_PERI_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn cpu_peri_timeout_addr(self) -> CPU_PERI_TIMEOUT_ADDR {
        unsafe { <CPU_PERI_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - CPU_PERI_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn cpu_peri_timeout_uid(self) -> CPU_PERI_TIMEOUT_UID {
        unsafe { <CPU_PERI_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - HP_PERI_TIMEOUT configuration register"]
    #[inline(always)]
    pub const fn hp_peri_timeout_conf(self) -> HP_PERI_TIMEOUT_CONF {
        unsafe { <HP_PERI_TIMEOUT_CONF>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - HP_PERI_TIMEOUT_ADDR register"]
    #[inline(always)]
    pub const fn hp_peri_timeout_addr(self) -> HP_PERI_TIMEOUT_ADDR {
        unsafe { <HP_PERI_TIMEOUT_ADDR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - HP_PERI_TIMEOUT_UID register"]
    #[inline(always)]
    pub const fn hp_peri_timeout_uid(self) -> HP_PERI_TIMEOUT_UID {
        unsafe { <HP_PERI_TIMEOUT_UID>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Rom-Table lock register"]
    #[inline(always)]
    pub const fn rom_table_lock(self) -> ROM_TABLE_LOCK {
        unsafe { <ROM_TABLE_LOCK>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Rom-Table register"]
    #[inline(always)]
    pub const fn rom_table(self) -> ROM_TABLE {
        unsafe { <ROM_TABLE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - MEM_TEST configuration register"]
    #[inline(always)]
    pub const fn mem_test_conf(self) -> MEM_TEST_CONF {
        unsafe { <MEM_TEST_CONF>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - configure rng_ring"]
    #[inline(always)]
    pub const fn rng_loop(self) -> RNG_LOOP {
        unsafe { <RNG_LOOP>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - debug"]
    #[inline(always)]
    pub const fn cache_mem_clk_fo(self) -> CACHE_MEM_CLK_FO {
        unsafe { <CACHE_MEM_CLK_FO>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x3e0 - redcy eco register."]
    #[inline(always)]
    pub const fn rnd_eco(self) -> RND_ECO {
        unsafe { <RND_ECO>::from_ptr(self.ptr.wrapping_add(992).cast()) }
    }
    #[doc = "0x3e4 - redcy eco low register."]
    #[inline(always)]
    pub const fn rnd_eco_low(self) -> RND_ECO_LOW {
        unsafe { <RND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(996).cast()) }
    }
    #[doc = "0x3e8 - redcy eco high register."]
    #[inline(always)]
    pub const fn rnd_eco_high(self) -> RND_ECO_HIGH {
        unsafe { <RND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(1000).cast()) }
    }
    #[doc = "0x3f4 - HP-SYSTEM debug register"]
    #[inline(always)]
    pub const fn debug(self) -> DEBUG {
        unsafe { <DEBUG>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3f8 - HP-SYSTEM clock gating configure register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Date register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "EXTERNAL DEVICE ENCRYPTION/DECRYPTION configuration register\n\nRead-write, reset value `0`. Fields: [`R`](external_device_encrypt_decrypt_control::R), [`W`](external_device_encrypt_decrypt_control::W)."]
pub type EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL = crate::Reg<
    external_device_encrypt_decrypt_control::EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_SPEC,
>;
#[doc = "EXTERNAL DEVICE ENCRYPTION/DECRYPTION configuration register"]
pub mod external_device_encrypt_decrypt_control;
#[doc = "HP memory usage configuration register\n\nRead-write, reset value `0`. Fields: [`R`](sram_usage_conf::R), [`W`](sram_usage_conf::W)."]
pub type SRAM_USAGE_CONF = crate::Reg<sram_usage_conf::SRAM_USAGE_CONF_SPEC>;
#[doc = "HP memory usage configuration register"]
pub mod sram_usage_conf;
#[doc = "HP anti-DPA security configuration register\n\nRead-write, reset value `0`. Fields: [`R`](sec_dpa_conf::R), [`W`](sec_dpa_conf::W)."]
pub type SEC_DPA_CONF = crate::Reg<sec_dpa_conf::SEC_DPA_CONF_SPEC>;
#[doc = "HP anti-DPA security configuration register"]
pub mod sec_dpa_conf;
#[doc = "CPU_PERI_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](cpu_peri_timeout_conf::R), [`W`](cpu_peri_timeout_conf::W)."]
pub type CPU_PERI_TIMEOUT_CONF = crate::Reg<cpu_peri_timeout_conf::CPU_PERI_TIMEOUT_CONF_SPEC>;
#[doc = "CPU_PERI_TIMEOUT configuration register"]
pub mod cpu_peri_timeout_conf;
#[doc = "CPU_PERI_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri_timeout_addr::R)."]
pub type CPU_PERI_TIMEOUT_ADDR = crate::Reg<cpu_peri_timeout_addr::CPU_PERI_TIMEOUT_ADDR_SPEC>;
#[doc = "CPU_PERI_TIMEOUT_ADDR register"]
pub mod cpu_peri_timeout_addr;
#[doc = "CPU_PERI_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](cpu_peri_timeout_uid::R)."]
pub type CPU_PERI_TIMEOUT_UID = crate::Reg<cpu_peri_timeout_uid::CPU_PERI_TIMEOUT_UID_SPEC>;
#[doc = "CPU_PERI_TIMEOUT_UID register"]
pub mod cpu_peri_timeout_uid;
#[doc = "HP_PERI_TIMEOUT configuration register\n\nRead-write, reset value `0x0002_ffff`. Fields: [`R`](hp_peri_timeout_conf::R), [`W`](hp_peri_timeout_conf::W)."]
pub type HP_PERI_TIMEOUT_CONF = crate::Reg<hp_peri_timeout_conf::HP_PERI_TIMEOUT_CONF_SPEC>;
#[doc = "HP_PERI_TIMEOUT configuration register"]
pub mod hp_peri_timeout_conf;
#[doc = "HP_PERI_TIMEOUT_ADDR register\n\nRead-only, reset value `0`. Fields: [`R`](hp_peri_timeout_addr::R)."]
pub type HP_PERI_TIMEOUT_ADDR = crate::Reg<hp_peri_timeout_addr::HP_PERI_TIMEOUT_ADDR_SPEC>;
#[doc = "HP_PERI_TIMEOUT_ADDR register"]
pub mod hp_peri_timeout_addr;
#[doc = "HP_PERI_TIMEOUT_UID register\n\nRead-only, reset value `0`. Fields: [`R`](hp_peri_timeout_uid::R)."]
pub type HP_PERI_TIMEOUT_UID = crate::Reg<hp_peri_timeout_uid::HP_PERI_TIMEOUT_UID_SPEC>;
#[doc = "HP_PERI_TIMEOUT_UID register"]
pub mod hp_peri_timeout_uid;
#[doc = "Rom-Table lock register\n\nRead-write, reset value `0`. Fields: [`R`](rom_table_lock::R), [`W`](rom_table_lock::W)."]
pub type ROM_TABLE_LOCK = crate::Reg<rom_table_lock::ROM_TABLE_LOCK_SPEC>;
#[doc = "Rom-Table lock register"]
pub mod rom_table_lock;
#[doc = "Rom-Table register\n\nRead-write, reset value `0`. Fields: [`R`](rom_table::R), [`W`](rom_table::W)."]
pub type ROM_TABLE = crate::Reg<rom_table::ROM_TABLE_SPEC>;
#[doc = "Rom-Table register"]
pub mod rom_table;
#[doc = "MEM_TEST configuration register\n\nRead-write, reset value `0x2228`. Fields: [`R`](mem_test_conf::R), [`W`](mem_test_conf::W)."]
pub type MEM_TEST_CONF = crate::Reg<mem_test_conf::MEM_TEST_CONF_SPEC>;
#[doc = "MEM_TEST configuration register"]
pub mod mem_test_conf;
#[doc = "configure rng_ring\n\nRead-write, reset value `0`. Fields: [`R`](rng_loop::R), [`W`](rng_loop::W)."]
pub type RNG_LOOP = crate::Reg<rng_loop::RNG_LOOP_SPEC>;
#[doc = "configure rng_ring"]
pub mod rng_loop;
#[doc = "debug\n\nRead-write, reset value `0`. Fields: [`R`](cache_mem_clk_fo::R), [`W`](cache_mem_clk_fo::W)."]
pub type CACHE_MEM_CLK_FO = crate::Reg<cache_mem_clk_fo::CACHE_MEM_CLK_FO_SPEC>;
#[doc = "debug"]
pub mod cache_mem_clk_fo;
#[doc = "redcy eco register.\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco::R), [`W`](rnd_eco::W)."]
pub type RND_ECO = crate::Reg<rnd_eco::RND_ECO_SPEC>;
#[doc = "redcy eco register."]
pub mod rnd_eco;
#[doc = "redcy eco low register.\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_low::R), [`W`](rnd_eco_low::W)."]
pub type RND_ECO_LOW = crate::Reg<rnd_eco_low::RND_ECO_LOW_SPEC>;
#[doc = "redcy eco low register."]
pub mod rnd_eco_low;
#[doc = "redcy eco high register.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rnd_eco_high::R), [`W`](rnd_eco_high::W)."]
pub type RND_ECO_HIGH = crate::Reg<rnd_eco_high::RND_ECO_HIGH_SPEC>;
#[doc = "redcy eco high register."]
pub mod rnd_eco_high;
#[doc = "HP-SYSTEM debug register\n\nRead-write, reset value `0x01`. Fields: [`R`](debug::R), [`W`](debug::W)."]
pub type DEBUG = crate::Reg<debug::DEBUG_SPEC>;
#[doc = "HP-SYSTEM debug register"]
pub mod debug;
#[doc = "HP-SYSTEM clock gating configure register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "HP-SYSTEM clock gating configure register"]
pub mod clock_gate;
pub use crate::dma::{date, DATE};
