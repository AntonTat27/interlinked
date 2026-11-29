BASE_URL ?= https://base.url/
STELLAR_NETWORK ?= testnet
# hash printed by "make install" in ../interlinked
WASM_HASH_SHORTENER ?=
# The admin signs every change. Give the name of a Stellar CLI identity
# (stellar keys add interlinked-admin --secret-key), or set ADMIN_SOURCE in the
# environment. Never write a secret seed in this file.
ADMIN_SOURCE ?= interlinked-admin
CONTRACT_ADDRESS ?= CCIEUAHIGNSU35GXVZAVP73CPXCN26ATSPAC7HS2UHXW3DAS2LGGORAN
ADMIN_ADDRESS ?= $(shell stellar keys address $(ADMIN_SOURCE))
#GAMPNK4NSGGZ6WGNMB3YSBCJX3ZX4AQYCXQY73B4OORLZQXJXP2PXPIA
APIKEY_V1 ?= GAMPNK4NSGGZ6WGNMB3YSBCJX3ZX4AQYCXQY73B4OORLZQXJXP2PXPIA
APIKEY_ACCESS ?= 255
APIKEY_TTL ?= 3600

TENANT_NAME ?= t0
TENANT_CODE ?= ff
TENANT_ID ?= 4b9411a9b28f9063ea75e5fee24bb2a8
SUBSCRIPTION_CODE ?= s1

build:
	cargo build --target wasm32-unknown-unknown --release
	stellar contract optimize --wasm ./target/wasm32-unknown-unknown/release/multi_tenancy.wasm

deploy: build
	$(if $(WASM_HASH_SHORTENER),,$(error set WASM_HASH_SHORTENER))
	stellar contract deploy --wasm ./target/wasm32-unknown-unknown/release/multi_tenancy.optimized.wasm \
			 --network $(STELLAR_NETWORK) --very-verbose \
			 --source-account $(ADMIN_SOURCE) \
			 -- --wasm_hash '"$(WASM_HASH_SHORTENER)"' --admin $(ADMIN_ADDRESS)

upgrade: build
	$(eval INSTALL_HASH := $(shell stellar contract install -q --network $(STELLAR_NETWORK) \
 			 --wasm ./target/wasm32-unknown-unknown/release/multi_tenancy.optimized.wasm \
			 --source-account $(ADMIN_SOURCE)))
	@echo "Install hash: $(INSTALL_HASH)"
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
			 --id $(CONTRACT_ADDRESS) \
 		 	 -- upgrade --new_wasm_hash '"$(INSTALL_HASH)"'

activate_subscriptions: add_subscription_plan add_update_resources_base add_update_resources_temporary add_update_resources_disposable


extend_ttl:
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
			 --id $(CONTRACT_ADDRESS) --send=yes \
 		 	 -- extend_ttl

extend_tenant_id_ttl:
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
			 --id $(CONTRACT_ADDRESS) --send=yes \
 		 	 -- extend_tenant_id_ttl --tenant_id $(TENANT_ID)


extend_tenant_code_ttl:
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
			 --id $(CONTRACT_ADDRESS) --send=yes \
 		 	 -- extend_tenant_code_ttl --tenant_code $(TENANT_CODE)

extend_subscription_plan_ttl:
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
			 --id $(CONTRACT_ADDRESS)  --send=yes \
 		 	 -- extend_subscription_plan_ttl --code $(SUBSCRIPTION_CODE)

set_api_key_v1:
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
    			 --id $(CONTRACT_ADDRESS) \
     		 	 -- set_api_key_v1 --key $(APIKEY_V1) --access $(APIKEY_ACCESS) --ttl $(APIKEY_TTL)

test:
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
    			 --id $(CONTRACT_ADDRESS) \
     		 	 -- add_tenant --tenant_id $(TENANT_NAME) \
     		 	 --base_url http://localhost \
     		 	 --admin $(ADMIN_ADDRESS)
#     		 	 --credentials "eyJJRCI6IjNCYVNWR28xaGlrV3VyZDFHZjI2U1lvVTNmT3BBNSt0N2JSWjI1OWVyRk09IiwiUHVibGljS2V5IjoicFFFQ0F5WWdBU0ZZSUU2ZklhYlVuNVhFK2FRUlBjN1BVOFFpTTJoSytXUFJOTEFpSHZoYVZ2NDZJbGdnRkN4UWdTUmJySHJVZldDNGVHK0U5bHJxZ0k5V0FJY25NeERWS1ZNVDJqWT0iLCJBdHRlc3RhdGlvblR5cGUiOiJub25lIiwiQXV0aGVudGljYXRvciI6eyJBQUdVSUQiOiJBQUFBQUFBQUFBQUFBQUFBQUFBQUFBPT0iLCJTaWduQ291bnQiOjAsIkNsb25lV2FybmluZyI6ZmFsc2V9fQ=="\
#     		 	 --public_key "041d1351316999a6df3e0e571dd5d37d437f19812c8ae7c3a069df435c0fee8b5a424501f14a6c13036639c9db0f889450f2e4b249b9b8be77e0d88f2611ce61b8" \

tenant_ext:
	stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
    			 --id $(CONTRACT_ADDRESS) \
     		 	 -- add_tenant_ext --tenant_id $(TENANT_NAME)  --tenant_code $(TENANT_CODE)\
     		 	 --credentials "eyJJRCI6IkUxcnlCTjljS3Q0NlkySVBJZVpJRmhkdVBvZ0wvclRSdURtMnU0ZFRRak09IiwiUHVibGljS2V5IjoicFFFQ0F5WWdBU0ZZSUc1QjVxam5xUUZtRmtuUW1BUWIvaElRKzFGOUVybWRmU05RYitRZlpZNVNJbGdnOTJzbkpSRDRkQnJvaVh6WVBPWHhFZ015cWNETXJCRy9lb0Y2Q2g0dlBuRT0iLCJBdHRlc3RhdGlvblR5cGUiOiJub25lIiwiQXV0aGVudGljYXRvciI6eyJBQUdVSUQiOiJBQUFBQUFBQUFBQUFBQUFBQUFBQUFBPT0iLCJTaWduQ291bnQiOjAsIkNsb25lV2FybmluZyI6ZmFsc2V9fQ=="\
     		 	 --public_key "046e41e6a8e7a901661649d098041bfe1210fb517d12b99d7d23506fe41f658e52f76b272510f8741ae8897cd83ce5f1120332a9c0ccac11bf7a817a0a1e2f3e71" \
     		 	 --base_url https://inl.one

add_subscription_plan:
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
        			 --id $(CONTRACT_ADDRESS) \
         		 	 -- add_update_plan --code s1 --name "base" --price 500 --frequency 30 --digits 2
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
					 --id $(CONTRACT_ADDRESS) \
					 -- add_update_plan --code s2 --name "advance" --price 1000 --frequency 30 --digits 2
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
        					 --id $(CONTRACT_ADDRESS) \
        					 -- add_update_plan --code s3 --name "profi" --price 2000 --frequency 30 --digits 2

add_update_resources_base:
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
        			 --id $(CONTRACT_ADDRESS) \
         		 	 -- add_update_resources --code_plan s1 --resource_code r1 --resource_name "base_link" \
         		 	 --resource_is_renewable false --resource_limit 5 --resource_max 30 --resource_price 10
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
					 --id $(CONTRACT_ADDRESS) \
					 -- add_update_resources --code_plan s2 --resource_code r1 --resource_name "base_link" \
                 	 --resource_is_renewable false --resource_limit 15 --resource_max 60 --resource_price 7
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
					 --id $(CONTRACT_ADDRESS) \
					 -- add_update_resources --code_plan s3 --resource_code r1 --resource_name "base_link" \
                	 --resource_is_renewable false --resource_limit 50 --resource_max 150 --resource_price 5

add_update_resources_temporary:
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
        			 --id $(CONTRACT_ADDRESS) \
         		 	 -- add_update_resources --code_plan s1 --resource_code r2 --resource_name "temporary_link" \
         		 	 --resource_is_renewable true --resource_limit 50 --resource_max 100 --resource_price 7
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
        			 --id $(CONTRACT_ADDRESS) \
         		 	 -- add_update_resources --code_plan s2 --resource_code r2 --resource_name "temporary_link" \
         		 	 --resource_is_renewable true --resource_limit 150 --resource_max 300 --resource_price 5
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
        			 --id $(CONTRACT_ADDRESS) \
         		 	 -- add_update_resources --code_plan s3 --resource_code r2 --resource_name "temporary_link" \
         		 	 --resource_is_renewable true --resource_limit 50 --resource_max 100 --resource_price 2

add_update_resources_disposable:
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
							 --id $(CONTRACT_ADDRESS) \
							 -- add_update_resources --code_plan s1 --resource_code r3 --resource_name "disposable_link" \
							 --resource_is_renewable true --resource_limit 50 --resource_max 150 --resource_price 15
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
							 --id $(CONTRACT_ADDRESS) \
							 -- add_update_resources --code_plan s2 --resource_code r3 --resource_name "disposable_link" \
							 --resource_is_renewable true --resource_limit 100 --resource_max 300 --resource_price 10
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
							 --id $(CONTRACT_ADDRESS) \
							 -- add_update_resources --code_plan s3 --resource_code r3 --resource_name "disposable_link" \
							 --resource_is_renewable true --resource_limit 150 --resource_max 450 --resource_price 5

set_tenant_subscription:
		stellar contract invoke  --network $(STELLAR_NETWORK)  --source-account $(ADMIN_SOURCE) \
					 --id $(CONTRACT_ADDRESS) \
					 -- set_subscription --tenant_id 75b33e4ae1bef6f6a28d49d4935c1392 --tenant_link h
					 --sub_code s1 --discount 0 --renew_date 0

unit_test:
	cargo test
